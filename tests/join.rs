//! What a join has to have.

use crossfade::{Curve, Error, Overlap, join};
use proptest::prelude::*;

/// A sound with two channels that has the same power in each frame, so that the volume of the join can be seen frame by frame. Two of them are as
/// alike as the cosine of the angle that there is between both.
fn turning(frames: u16, level: f64, angle: f64) -> Vec<f32> {
    let frame = |index: u16| (f64::from(index) * 0.37 + angle).sin_cos();
    (0..frames)
        .map(frame)
        .flat_map(|(up, side)| [level * side, level * up])
        .map(narrow)
        .collect()
}

#[allow(clippy::cast_possible_truncation, reason = "to the nearest f32")]
fn narrow(sample: f64) -> f32 {
    sample as f32
}

fn power(frame: &[f32]) -> f64 {
    frame.iter().map(|&sample| f64::from(sample).powi(2)).sum()
}

/// The power that there should be in a frame: it goes from the one of the first sound to the one of the second one.
fn expected(index: u16, frames: u16, end: f64, start: f64) -> f64 {
    let (up, down) = ((f64::from(index) + 1.0) / (f64::from(frames) + 1.0)
        * std::f64::consts::FRAC_PI_2)
        .sin_cos();
    (down * end).powi(2) + (up * start).powi(2)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    /// For any two volumes, and from the same sound to one that cancels half of the other, no frame has more or less power than it should.
    #[test]
    fn the_volume(frames in 1_u16..300, end in 0.001_f64..1.0, start in 0.001_f64..1.0, likeness in -0.499_f64..1.0) {
        let (mut mixed, next) = (turning(frames, end, 0.0), turning(frames, start, likeness.acos()));
        let overlap = join(&mut mixed, &next, 2).unwrap();
        prop_assert!((overlap.likeness() - likeness).abs() < 1e-4);
        for (index, frame) in (0..frames).zip(mixed.as_chunks::<2>().0) {
            let ratio = power(frame) / expected(index, frames, end, start);
            prop_assert!((ratio - 1.0).abs() < 1e-4, "{ratio} in {index}");
        }
    }

    /// If they cancel each other more than that, the gains have a limit.
    #[test]
    fn opposite(frames in 1_u16..300, end in 0.001_f64..1.0, start in 0.001_f64..1.0, likeness in -1.0_f64..-0.501) {
        let of = |likeness: f64| {
            let mut overlap = Overlap::new();
            overlap.add(&turning(frames, end, 0.0), &turning(frames, start, likeness.acos())).unwrap();
            overlap.curve()
        };
        let (found, limit) = (of(likeness), of(-0.5));
        for index in 0..usize::from(frames) {
            let (one, other) = (found.gains(index, frames.into()), limit.gains(index, frames.into()));
            prop_assert!((one.0 - other.0).abs() < 1e-4 && (one.1 - other.1).abs() < 1e-4);
            prop_assert!(one.0.max(one.1) < 2_f64.sqrt());
        }
    }

    /// Any samples: nothing but numbers comes out, and with an error nothing changes.
    #[test]
    fn any_samples(both in prop::collection::vec((any::<f32>(), any::<f32>()), 0..40), channels in 0_usize..5, bad in any::<bool>()) {
        let half = |sample: f32| if sample.is_finite() || bad { sample / 2.0 } else { 1.0 };
        let (end, start): (Vec<_>, Vec<_>) = both.into_iter().map(|(end, start)| (half(end), half(start))).unzip();
        let mut mixed = end.clone();
        let is_finite = end.iter().chain(&start).all(|sample| sample.is_finite());
        let is_complete = channels > 0 && end.len() % channels == 0;
        match join(&mut mixed, &start, channels) {
            Ok(_) => {
                prop_assert!(is_finite && is_complete);
                prop_assert!(mixed.iter().all(|sample| sample.is_finite()));
            }
            Err(error) => {
                prop_assert_eq!(error, if is_finite { Error::Channels } else { Error::NotFinite });
                prop_assert!(!(is_finite && is_complete));
                let bits = |samples: &[f32]| samples.iter().map(|sample| sample.to_bits()).collect::<Vec<_>>();
                prop_assert_eq!(bits(&mixed), bits(&end));
            }
        }
    }

    /// In pieces it is the same as at once, and what is heard backwards is the same join backwards.
    #[test]
    fn pieces_and_backwards(both in prop::collection::vec((-1.0_f32..1.0, -1.0_f32..1.0), 1..60), cut in any::<prop::sample::Index>()) {
        let (end, start): (Vec<_>, Vec<_>) = both.into_iter().unzip();
        let mut once = end.clone();
        let whole = join(&mut once, &start, 1).unwrap();
        let cut = cut.index(end.len());
        let mut pieces = Overlap::new();
        pieces.add(&end[..cut], &start[..cut]).unwrap();
        // One that fails does not count.
        prop_assert_eq!(pieces.add(&[1.0, f32::NAN], &[1.0, 1.0]), Err(Error::NotFinite));
        prop_assert_eq!(pieces.add(&[1.0], &[]), Err(Error::Length { end: 1, start: 0 }));
        pieces.add(&end[cut..], &start[cut..]).unwrap();
        prop_assert_eq!(pieces, whole);
        let back = |samples: &[f32]| samples.iter().rev().copied().collect::<Vec<_>>();
        let mut other = back(&start);
        join(&mut other, &back(&end), 1).unwrap();
        for (one, other) in once.iter().zip(back(&other)) {
            prop_assert!((one - other).abs() < 1e-6);
        }
    }
}

#[test]
fn the_same_sound() {
    let sound = turning(500, 0.8, 1.0);
    let mut mixed = sound.clone();
    assert!((join(&mut mixed, &sound, 2).unwrap().likeness() - 1.0).abs() < 1e-12);
    assert!(
        mixed
            .iter()
            .zip(&sound)
            .all(|(one, other)| (one - other).abs() < 1e-7)
    );
    for index in 0..100 {
        let (down, up) = Curve::SAME.gains(index, 100);
        assert!((down + up - 1.0).abs() < 1e-15);
    }
    // Upside down.
    let opposite: Vec<_> = sound.iter().map(|sample| -sample).collect();
    assert!((join(&mut mixed, &opposite, 2).unwrap().likeness() + 1.0).abs() < 1e-12);
}

/// Without a limit, some of these are 1.0000000000000002.
#[test]
fn never_more_than_the_same() {
    for number in 1..2_000_u16 {
        let sound = [f32::from(number) * 0.1, f32::from(number) * 0.3, 0.7];
        for (other, expected) in [(sound, 1.0), (sound.map(|sample| -sample), -1.0)] {
            let likeness = join(&mut sound.clone(), &other, 1).unwrap().likeness();
            assert!(likeness.abs() <= 1.0, "{likeness}");
            assert!((likeness - expected).abs() < 1e-15, "{likeness}");
        }
    }
}

#[test]
fn from_a_silence() {
    // There is nothing to compare: it is the start of equal power.
    let (sound, silence) = (turning(100, 0.5, 0.0), vec![0.0; 200]);
    for (end, start) in [(&sound, &silence), (&silence, &sound)] {
        let mut mixed = end.clone();
        let overlap = join(&mut mixed, start, 2).unwrap();
        assert!(overlap.likeness().abs() < 1e-15);
        for index in 0..100 {
            let (found, expected) = (
                overlap.curve().gains(index, 100),
                Curve::DIFFERENT.gains(index, 100),
            );
            assert!((found.0 - expected.0).abs() < 1e-15 && (found.1 - expected.1).abs() < 1e-15);
        }
    }
    let mut mixed = silence.clone();
    assert_eq!(
        join(&mut mixed, &silence, 2).unwrap().curve(),
        Curve::DIFFERENT
    );
    assert_eq!(mixed, silence);
    assert_eq!(Overlap::default().curve(), Curve::DIFFERENT);
}

#[test]
fn the_ends() {
    // The step from the last frame that is not of the join to the first one that is, is as small as the rest.
    for curve in [Curve::DIFFERENT, Curve::SAME] {
        let mut before = (1.0, 0.0);
        for index in 0..=1_000 {
            let now = curve.gains(index, 1_000);
            assert!(now.0 < before.0 && now.1 > before.1, "{index}");
            assert!(
                before.0 - now.0 < 0.0016 && now.1 - before.1 < 0.0016,
                "{index}"
            );
            before = now;
        }
        assert_eq!(before, (0.0, 1.0));
        assert_eq!(curve.gains(0, 0), (0.0, 1.0));
        assert_eq!(curve.gains(usize::MAX, 5), (0.0, 1.0));
        let (down, up) = curve.gains(0, 1);
        assert!((down - up).abs() < 1e-15);
    }
}

#[test]
fn what_is_refused() {
    let mut end = [0.5, 0.25, 0.125];
    assert_eq!(
        join(&mut end, &[0.0; 2], 1),
        Err(Error::Length { end: 3, start: 2 })
    );
    assert_eq!(
        join(&mut end, &[0.0; 4], 1),
        Err(Error::Length { end: 3, start: 4 })
    );
    assert_eq!(join(&mut end, &[0.0; 3], 2), Err(Error::Channels));
    assert_eq!(join(&mut end, &[0.0; 3], 0), Err(Error::Channels));
    assert_eq!(
        join(&mut end, &[0.0, f32::INFINITY, 0.0], 1),
        Err(Error::NotFinite)
    );
    assert_eq!(
        end.map(f32::to_bits),
        [0.5_f32, 0.25, 0.125].map(f32::to_bits)
    );
    assert_eq!(join(&mut [], &[], 0), Err(Error::Channels));
    assert_eq!(join(&mut [], &[], 2), Ok(Overlap::new()));
    let texts = [
        Error::Length { end: 3, start: 2 },
        Error::Channels,
        Error::NotFinite,
    ]
    .map(|error| error.to_string());
    assert_eq!(
        texts,
        [
            "the end has 3 samples and the start has 2",
            "the samples are not complete frames of that many channels",
            "there is a sample that is infinite or NaN"
        ]
    );
}
