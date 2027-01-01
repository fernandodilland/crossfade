# crossfade

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![crates.io downloads](https://img.shields.io/crates/d/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![docs.rs](https://img.shields.io/docsrs/crossfade?style=social&logo=docsdotrs)](https://docs.rs/crossfade)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/crossfade/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/crossfade/actions/workflows/ci.yml)

把两段声音衔接起来，音量既不凹陷也不跳变：先测量它们有多相似，再据此得出交叉淡化的曲线。

从一段声音过渡到另一段时，前一段逐渐减弱，后一段逐渐增强。没有任何一条固定曲线能适用于所有情况：

- 用**直线**（linear）时，两首歌在中间会有 3 dB 的凹陷。
- 用**等功率**（equal power）时，一个音符的循环会有 3 dB 的跳变。
- 介于两者之间的情况，比如在同一处录下的两条素材，两种曲线都不对。

本 crate 会进行测量，对所有这些情况都正确。它适用于播放器、采样器和音频编辑器。

```text
                               alike straight lines  equal power  crossfade
the loop of a note              1.00        +0.0 dB      +2.9 dB    +0.0 dB
two sounds that share half      0.71        -0.6 dB      +2.3 dB    +0.0 dB
two chords                     -0.03        -3.0 dB      -0.2 dB    -0.1 dB
two noises                      0.03        -2.7 dB      +0.1 dB    +0.0 dB
```

（图中各行从上到下为：一个音符的循环、共享一半的两段声音、两个和弦、两段噪声；各列依次为：相似度、直线、等功率、crossfade。）

## 用法

```sh
cargo add crossfade
```

```rust
// The last samples of one sound and the first ones of the other, with 2 channels.
crossfade::join(&mut end, &start, 2)?;
```

（注释：一段声音的最后几个样本和另一段声音的最前几个样本，双声道。）

结果保存在 `end` 中。它之前和 `start` 之后的音频保持原样：衔接处的样本不会重复，也不会遗漏。

如果各声道是分开的，或者声音是一段一段传来的，或者样本不是 `f32`，可以使用拆成两半的 `join`：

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

（注释：left[index] * down + next_left[index] * up，右声道同样处理。）

如果在衔接之前拿不到样本，还有两条固定的曲线：`Curve::DIFFERENT`，即等功率那条，以及 `Curve::SAME`，用于两段几乎相同的声音。

## 耳朵听到的效果

表中是 2 秒衔接处的响度相对于两侧响度的数值，取偏差最大之处。响度用 `ffmpeg` 的 `ebur128` 测量；固定曲线的衔接（`acrossfade` 配合 `tri` 和 `qsin`）也是由它完成的：

| | 相似度 | 直线 | 等功率 | `crossfade` |
|---|--:|--:|--:|--:|
| 一个音符的循环 | 1.00 | 0.0 dB | +3.0 dB | 0.0 dB |
| 共享一半的两条素材 | 0.49 | −1.2 dB | +1.8 dB | +0.3 dB |
| 两个和弦 | 0.00 | −3.2 dB | +0.4 dB | +0.4 dB |
| 两段噪声 | 0.01 | −3.1 dB | −0.2 dB | −0.3 dB |
| 两段噪声（立体声） | 0.02 | −2.8 dB | +0.1 dB | 0.0 dB |

在 48 kHz 下衔接 10 秒立体声需要 14 ms，衔接 20 ms 只需 27 µs。它不分配内存。

## 它不做的事

- 它不寻找最佳衔接点，也不对齐节拍或音调。
- 它不把两段声音调成一样响：音量是从一段的音量过渡到另一段的音量。
- 每次衔接只测量一次。如果两段声音开头相似而结尾不相似，音量会有轻微偏移。
- 如果一段声音会抵消另一段（`likeness` 低于 −0.5），仍会出现凹陷，因为不加限制的话增益会没有上限。最高增益为 1.41。如果相似度接近 −1，请把其中一段反转。
- 同一段声音的两份拷贝如果相差几个样本，在混合期间听起来空洞，无论用哪条曲线都一样。
- 和等功率一样，两个满刻度声音的混合可能超过 1.0。用 `f32` 时不会丢失，但转换成 16 位之前必须加以限幅。
- 片段不足 20 ms 时，相似度只由很少几个波形决定，音量可能偏差几个分贝。

## 公式

设 `s` 和 `c` 为从 0 转到四分之一圈的正弦和余弦，`r` 为相似度（样本的相关性），增益为 `c · k` 和 `s · k`，其中 `k = 1 / √(1 + 2 · r · s · c)`。它出自 M. Fink、M. Holters 和 U. Zölzer 的 *Signal-Matched Power-Complementary Cross-Fading and Dry-Wet Mixing*，DAFx-16，2016。他们假设两段声音一样响。若一段的功率为 `A`，另一段为 `B`，误差最多可达 2.9 dB，因此这里让功率按 `c² · A + s² · B` 从一段过渡到另一段：

```text
k = 1 / √(1 + 2 · r · s · c · √(A · B) / (c² · A + s² · B))
```

音量相同时，它就是论文中的公式；一段完全无声时，它退化为等功率。这一部分不是论文里的。

## 如何验证

- 300 次随机衔接，与按 50 位精度计算的公式对比。
- 等功率曲线与 `ffmpeg` 的曲线逐样本对比。
- 2,000 次已知相似度和音量的随机声音衔接：每一帧的功率都与其应有值一致。
- 任意样本，包括无穷大和 `NaN`：要么报错，要么得到一个数，绝不会得到 `NaN`。

## 最低支持的 Rust 版本

Rust 1.88。没有任何依赖。

## 参与贡献

欢迎报告缺陷、提出想法和提交拉取请求。请先阅读
[CONTRIBUTING.md](../CONTRIBUTING.md)，疑问请使用
[Discussions](https://github.com/fernandodilland/crossfade/discussions)。

## 许可证

[crossfade](https://github.com/fernandodilland/crossfade) 按 [MIT 许可证](../LICENSE)发布。
版权所有 (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
