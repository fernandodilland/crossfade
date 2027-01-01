# crossfade

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![crates.io downloads](https://img.shields.io/crates/d/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![docs.rs](https://img.shields.io/docsrs/crossfade?style=social&logo=docsdotrs)](https://docs.rs/crossfade)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/crossfade/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/crossfade/actions/workflows/ci.yml)

Joins two sounds without a dip or a jump in the volume: measures how alike they are, and from that gets the curve of the crossfade.

To go from a sound to another one, the first one goes down while the second one goes up. No fixed curve is right for everything:

- With **straight lines**, two songs have a dip of 3 dB in the middle.
- With **equal power**, the loop of a note has a jump of 3 dB.
- What is in between, as two takes of the same place, is wrong with both.

This crate measures it and is right with all of them. It is for players, samplers and editors.

```text
                               alike straight lines  equal power  crossfade
the loop of a note              1.00        +0.0 dB      +2.9 dB    +0.0 dB
two sounds that share half      0.71        -0.6 dB      +2.3 dB    +0.0 dB
two chords                     -0.03        -3.0 dB      -0.2 dB    -0.1 dB
two noises                      0.03        -2.7 dB      +0.1 dB    +0.0 dB
```

## Usage

```sh
cargo add crossfade
```

```rust
// The last samples of one sound and the first ones of the other, with 2 channels.
crossfade::join(&mut end, &start, 2)?;
```

The result is in `end`. What goes before it and after `start` stays as it is: no sample of the join is repeated or left out.

If each channel is apart, or the sounds come in pieces, or they are not `f32`, there are the two halves of `join`:

```rust
use crossfade::Overlap;

let mut overlap = Overlap::new();
overlap.add(&left, &next_left)?;
overlap.add(&right, &next_right)?;

let curve = overlap.curve();
for index in 0..frames {
    let (down, up) = curve.gains(index, frames);
    // left[index] * down + next_left[index] * up, and the same for the right one.
}
```

If the samples are not known before the join, there are two fixed curves: `Curve::DIFFERENT`, which is the one of equal power, and `Curve::SAME`, for two sounds that are
almost the same one.

## What the ear gets

The loudness in a join of 2 seconds, against the one of both sides, where it is furthest from it. It was measured with the `ebur128` of `ffmpeg`, which also made the joins with
fixed curves (`acrossfade` with `tri` and `qsin`):

| | Alike | Straight lines | Equal power | `crossfade` |
|---|--:|--:|--:|--:|
| The loop of a note | 1.00 | 0.0 dB | +3.0 dB | 0.0 dB |
| Two takes that share half | 0.49 | −1.2 dB | +1.8 dB | +0.3 dB |
| Two chords | 0.00 | −3.2 dB | +0.4 dB | +0.4 dB |
| Two noises | 0.01 | −3.1 dB | −0.2 dB | −0.3 dB |
| Two noises, in stereo | 0.02 | −2.8 dB | +0.1 dB | 0.0 dB |

To join 10 seconds of stereo at 48 kHz takes 14 ms, and 20 ms take 27 µs. It does not allocate memory.

## What it does not do

- It does not look for the best place to join, and does not align beats or tones.
- It does not make both sounds equally loud: it goes from the volume of one to the volume of the other.
- It measures once for each join. If the sounds are alike at the start and not at the end, the volume moves a little.
- If one sound cancels the other one (`likeness` below −0.5), there is still a dip, because without a limit the gains would have no end. The highest gain is 1.41. If it is near
  −1, turn one of them upside down.
- Two copies of a sound that are some samples apart sound hollow while they are mixed, with any curve.
- As with equal power, the mix of two sounds that are at full scale can go over 1.0. With `f32` nothing is lost, but it has to be limited before it is converted to 16 bits.
- With pieces of less than 20 ms, the likeness is of very few waves, and the volume can be some decibels off.

## The formula

With `s` and `c` the sine and the cosine that go from 0 to a quarter of a turn, and `r` the likeness (the correlation of the samples), the gains are `c · k` and `s · k`, with
`k = 1 / √(1 + 2 · r · s · c)`. It is from M. Fink, M. Holters and U. Zölzer, *Signal-Matched Power-Complementary Cross-Fading and Dry-Wet Mixing*, DAFx-16, 2016. They assume that both
sounds are equally loud. If one has a power of `A` and the other one of `B`, that makes an error of up to 2.9 dB, so here the power goes from one to the other, as `c² · A + s² · B`:

```text
k = 1 / √(1 + 2 · r · s · c · √(A · B) / (c² · A + s² · B))
```

With the same volume it is the formula of the article, and if one is silent it is equal power. That part is not from the article.

## How it was checked

- 300 random joins against the formula calculated with 50 digits.
- The curve of equal power against the one of `ffmpeg`, sample by sample.
- 2,000 random joins of sounds with a known likeness and volume: each frame has the power that it should.
- Any samples, also infinite ones and `NaN`: there is an error or a number, and never a `NaN`.

## Minimum supported Rust version

Rust 1.88. There are no dependencies.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/crossfade/discussions) for questions.

## License

[crossfade](https://github.com/fernandodilland/crossfade) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
