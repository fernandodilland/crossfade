//! Joins two sounds without a dip or a jump in the volume.
//!
//! To go from a sound to another one, the first one goes down while the second one goes up. If both are alike, as in the loop of a note, straight
//! lines are right, and the curves of "equal power" make a jump of 3 dB. If they have nothing in common, as two songs, it is the opposite: with
//! straight lines there is a dip of 3 dB. This crate measures how alike they are, and gets the curve for that.
//!
//! ```
//! # let (mut end, start) = (vec![0.5_f32; 960], vec![0.5_f32; 960]);
//! // The last samples of one sound and the first ones of the other, with 2 channels.
//! crossfade::join(&mut end, &start, 2)?;
//! # assert!(end.iter().all(|sample| (sample - 0.5).abs() < 1e-6));
//! # Ok::<(), crossfade::Error>(())
//! ```
//!
//! [`Overlap`] and [`Curve`] are the two halves of [`join`], for sounds that come in pieces, that have each channel apart, or that are not `f32`.

use std::error;
use std::f64::consts::FRAC_PI_2;
use std::fmt;

/// The lowest likeness that is corrected. With less than this, one sound cancels the other one, and to correct it there would be no limit for the gain.
const LOWEST: f64 = -0.5;

/// Joins the end of a sound with the start of another one, which last the same. The result is in `end`.
///
/// What goes before `end` and after `start` stays as it is: all the samples of the join are a mix of both, and none is repeated.
///
/// `channels` is how many there are in turns, such as 2 for left, right, left, right. All of them have the same curve.
///
/// # Errors
///
/// If they do not have the same samples, if there is an incomplete frame, or if a sample is infinite or `NaN`. Then `end` does not change.
///
/// ```
/// let (mut end, start) = ([0.5, 0.5, 0.5], [0.0, 0.0, 0.0]);
/// crossfade::join(&mut end, &start, 1)?;
/// assert_eq!(end.map(|sample| (sample * 1_000.0).round()), [462.0, 354.0, 191.0]);
/// # Ok::<(), crossfade::Error>(())
/// ```
pub fn join(end: &mut [f32], start: &[f32], channels: usize) -> Result<Overlap, Error> {
    let mut overlap = Overlap::new();
    overlap.add(end, start)?;
    if channels == 0 || !end.len().is_multiple_of(channels) {
        return Err(Error::Channels);
    }
    let (curve, frames) = (overlap.curve(), end.len() / channels);
    let both = end
        .chunks_exact_mut(channels)
        .zip(start.chunks_exact(channels));
    for (index, (end, start)) in both.enumerate() {
        let (down, up) = curve.gains(index, frames);
        for (end, start) in end.iter_mut().zip(start) {
            *end = mix(f64::from(*end) * down + f64::from(*start) * up);
        }
    }
    Ok(overlap)
}

#[allow(clippy::cast_possible_truncation, reason = "to the nearest f32")]
fn mix(sample: f64) -> f32 {
    sample as f32
}

/// What two sounds that are going to be joined have in common.
///
/// ```
/// use crossfade::Overlap;
///
/// # let [left, right, next_left, next_right] = [[0.1, 0.2], [0.3, 0.1], [0.1, 0.2], [0.3, 0.1]];
/// # let frames = 2;
/// // Each channel apart, or the pieces as they come.
/// let mut overlap = Overlap::new();
/// overlap.add(&left, &next_left)?;
/// overlap.add(&right, &next_right)?;
///
/// let curve = overlap.curve();
/// for index in 0..frames {
///     let (down, up) = curve.gains(index, frames);
///     let mixed = left[index] * down as f32 + next_left[index] * up as f32;
///     // …
/// #   assert!((mixed - left[index]).abs() < 1e-6);
/// }
/// # Ok::<(), crossfade::Error>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Overlap {
    end: f64,
    start: f64,
    both: f64,
}

impl Overlap {
    /// Without any sample.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            end: 0.0,
            start: 0.0,
            both: 0.0,
        }
    }

    /// Adds samples of the end of a sound, and the ones that sound at the same time from the start of the other one.
    ///
    /// # Errors
    ///
    /// If there are not as many of one as of the other, or if one of them is infinite or `NaN`. Then none is added.
    pub fn add(&mut self, end: &[f32], start: &[f32]) -> Result<(), Error> {
        if end.len() != start.len() {
            return Err(Error::Length {
                end: end.len(),
                start: start.len(),
            });
        }
        let mut sum = *self;
        for (&end, &start) in end.iter().zip(start) {
            let (end, start) = (f64::from(end), f64::from(start));
            sum.end += end * end;
            sum.start += start * start;
            sum.both += end * start;
        }
        // The squares of an `f32` do not overflow, so this is only if there was one that is not a number.
        if !(sum.end + sum.start).is_finite() {
            return Err(Error::NotFinite);
        }
        *self = sum;
        Ok(())
    }

    /// How alike they are: 1 if they are the same one, 0 if they have nothing in common or one is silent, and -1 if one is the other one upside down. The volume
    /// does not count.
    ///
    /// If it is near -1, the join has a dip with any curve: it is better to turn one of them upside down.
    #[must_use]
    pub fn likeness(&self) -> f64 {
        let levels = self.end.sqrt() * self.start.sqrt();
        if levels > 0.0 {
            (self.both / levels).clamp(-1.0, 1.0)
        } else {
            0.0
        }
    }

    /// The curve that takes the volume from the one of the first sound to the one of the second one, without a dip or a jump.
    #[must_use]
    pub fn curve(&self) -> Curve {
        let Self { end, start, .. } = *self;
        if end + start > 0.0 {
            // This does not overflow either: the squares of an `f32` are far from the limits of an `f64`.
            let both = 2.0 * self.likeness().max(LOWEST) * (end * start).sqrt();
            Curve { end, start, both }
        } else {
            Curve::DIFFERENT
        }
    }
}

/// How much of each sound there is, from the start of the join to its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curve {
    /// The power of each one.
    end: f64,
    start: f64,
    /// What there would be of more in the power of the sum.
    both: f64,
}

impl Curve {
    /// For two sounds that have nothing in common. It is the one of "equal power": a quarter of a cosine and of a sine.
    pub const DIFFERENT: Self = Self {
        end: 1.0,
        start: 1.0,
        both: 0.0,
    };

    /// For two sounds that are almost the same one, with the same volume. The two gains add up to 1.
    pub const SAME: Self = Self {
        end: 1.0,
        start: 1.0,
        both: 2.0,
    };

    /// What to multiply each sound by in a frame, from the first one, which is 0, up to `frames`: first the one that ends and then the one that starts.
    ///
    /// No frame of the join is of only one of the sounds. After the last one, there is only the second one.
    #[must_use]
    pub fn gains(&self, index: usize, frames: usize) -> (f64, f64) {
        if index >= frames {
            return (0.0, 1.0);
        }
        let (up, down) = ((number(index) + 1.0) / (number(frames) + 1.0) * FRAC_PI_2).sin_cos();
        let power = down * down * self.end + up * up * self.start;
        let fix = (power / (power + up * down * self.both)).sqrt();
        (down * fix, up * fix)
    }
}

#[allow(
    clippy::cast_precision_loss,
    reason = "there are not 2^53 frames, and with more it is near enough"
)]
fn number(count: usize) -> f64 {
    count as f64
}

/// Why two sounds could not be joined.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// The two pieces do not have the same samples.
    Length {
        /// How many there are of the sound that ends.
        end: usize,
        /// How many there are of the one that starts.
        start: usize,
    },
    /// There are no channels, or the last frame does not have all of them.
    Channels,
    /// There is a sample that is infinite or `NaN`.
    NotFinite,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { end, start } => {
                write!(f, "the end has {end} samples and the start has {start}")
            }
            Self::Channels => {
                f.write_str("the samples are not complete frames of that many channels")
            }
            Self::NotFinite => f.write_str("there is a sample that is infinite or NaN"),
        }
    }
}

impl error::Error for Error {}
