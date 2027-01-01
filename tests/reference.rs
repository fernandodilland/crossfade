//! Against the formula with 50 digits, and against the curve of `ffmpeg`.

use crossfade::{Curve, Overlap};

/// 300 random joins, calculated with `mpmath` from the exact value of the samples.
#[test]
fn the_formula() {
    let cases = include_str!("formula.txt").lines().map(|line| {
        let parts: Vec<&str> = line.split(' ').collect();
        let samples = |text: &str| -> Vec<f32> {
            let bits = text
                .split(',')
                .map(|hex| u32::from_str_radix(hex, 16).unwrap());
            bits.map(f32::from_bits).collect()
        };
        let mut overlap = Overlap::new();
        overlap.add(&samples(parts[0]), &samples(parts[1])).unwrap();
        let (down, up) = overlap
            .curve()
            .gains(parts[2].parse().unwrap(), parts[3].parse().unwrap());
        let expected = [4, 5, 6].map(|part| parts[part].parse::<f64>().unwrap());
        for (found, expected) in [overlap.likeness(), down, up].into_iter().zip(expected) {
            assert!((found - expected).abs() < 1e-14, "{found} {line}");
        }
    });
    assert_eq!(cases.count(), 300);
}

/// The two gains of `acrossfade=c1=qsin:c2=qsin` in 48 samples, of `ffmpeg` 7.1. It leaves the last one of the first sound and the first one of
/// the second one in silence: its place `i` of 48 is here the `i - 1` of 47.
#[test]
fn equal_power() {
    let lines: Vec<_> = include_str!("ffmpeg.txt")
        .lines()
        .map(|line| line.split_once(' ').unwrap())
        .collect();
    assert_eq!(lines.len(), 48);
    for (index, (down, up)) in lines.iter().enumerate() {
        let near =
            |found: f64, expected: &str| (found - expected.parse::<f64>().unwrap()).abs() < 1e-15;
        assert!(near(Curve::DIFFERENT.gains(index, 47).0, down), "{index}");
        if index > 0 {
            assert!(near(Curve::DIFFERENT.gains(index - 1, 47).1, up), "{index}");
        }
    }
}
