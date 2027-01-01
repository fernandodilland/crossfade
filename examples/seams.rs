//! The volume in the middle of some joins, with each curve. Run it with `cargo run --release --example seams`.

use crossfade::{Overlap, join};
use std::f32::consts::{FRAC_PI_2, TAU};

const RATE: f32 = 48_000.0;
/// 200 ms.
const LENGTH: usize = 9_600;

/// Some notes that sound at once, each one with 8 harmonics that start anywhere.
fn chord(notes: &[f32], from: usize) -> Vec<f32> {
    let sample = |index: usize| {
        let time = count(index + from) / RATE;
        let waves = notes
            .iter()
            .flat_map(|note| (1_u8..9).map(move |harmonic| (note, f32::from(harmonic))));
        waves
            .map(|(note, harmonic)| {
                (TAU * note * harmonic * time + note * harmonic).sin() / harmonic / 8.0
            })
            .sum()
    };
    (0..LENGTH).map(sample).collect()
}

/// The sound of a wave on the beach, which never repeats.
fn noise(mut seed: u32) -> Vec<f32> {
    let next = |_| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        f32::from(i16::from_ne_bytes([
            seed.to_le_bytes()[1],
            seed.to_le_bytes()[2],
        ])) / 65_536.0
    };
    (0..LENGTH).map(next).collect()
}

#[allow(clippy::cast_precision_loss, reason = "there are few samples")]
fn count(samples: usize) -> f32 {
    samples as f32
}

/// The volume of the third part that is in the middle.
fn middle(samples: impl Iterator<Item = f32>) -> f32 {
    samples
        .skip(LENGTH / 3)
        .take(LENGTH / 3)
        .map(|sample| sample * sample)
        .sum::<f32>()
        .log10()
        * 10.0
}

fn main() -> Result<(), crossfade::Error> {
    let half: Vec<_> = noise(7)
        .iter()
        .zip(&noise(8))
        .map(|(one, other)| (one + other) / 2.0_f32.sqrt())
        .collect();
    let cases = [
        (
            "the loop of a note",
            chord(&[220.0], 96_000),
            chord(&[220.0], 0),
        ),
        ("two sounds that share half", noise(7), half),
        (
            "two chords",
            chord(&[220.0, 277.2, 329.6], 0),
            chord(&[246.9, 311.1, 370.0], 0),
        ),
        ("two noises", noise(1), noise(2)),
    ];
    println!(
        "{:<28}{:>8}{:>15}{:>13}{:>11}",
        "", "alike", "straight lines", "equal power", "crossfade"
    );
    for (name, end, start) in cases {
        let mut overlap = Overlap::new();
        overlap.add(&end, &start)?;
        let mix = |gains: fn(f32) -> (f32, f32)| {
            let both = end.iter().zip(&start).enumerate();
            middle(both.map(move |(index, (end, start))| {
                let (down, up) = gains((count(index) + 1.0) / (count(LENGTH) + 1.0));
                end * down + start * up
            }))
        };
        let expected = f32::midpoint(
            10_f32.powf(middle(end.iter().copied()) / 10.0),
            10_f32.powf(middle(start.iter().copied()) / 10.0),
        );
        let expected = expected.log10() * 10.0;
        let (straight, power) = (
            mix(|place| (1.0 - place, place)),
            mix(|place| ((place * FRAC_PI_2).cos(), (place * FRAC_PI_2).sin())),
        );
        let mut joined = end.clone();
        join(&mut joined, &start, 1)?;
        let [straight, power, joined] =
            [straight, power, middle(joined.into_iter())].map(|level| {
                let change = level - expected;
                // Without a zero that is negative.
                format!("{:+.1} dB", (change * 10.0).round() / 10.0 + 0.0)
            });
        println!(
            "{name:<28}{:>8.2}{straight:>15}{power:>13}{joined:>11}",
            overlap.likeness()
        );
    }
    Ok(())
}
