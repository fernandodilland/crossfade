# crossfade

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![crates.io downloads](https://img.shields.io/crates/d/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![docs.rs](https://img.shields.io/docsrs/crossfade?style=social&logo=docsdotrs)](https://docs.rs/crossfade)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/crossfade/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/crossfade/actions/workflows/ci.yml)

2つの音をつなぐとき、音量の落ち込みも跳ね上がりも起こさないように、両者がどれだけ似ているかを測り、そこからクロスフェードの曲線を求めます。

ある音から別の音へ移るには、最初の音を下げながら2番目の音を上げていきます。あらゆる場合に正しくなる固定曲線というものはありません。

- **直線**では、2曲の組み合わせで中央に3 dBの落ち込みが生じます。
- **等電力**では、1音のループで3 dBの跳ね上がりが生じます。
- 中間に当たるもの、たとえば同じ場所の2テイクは、そのどちらでもうまくいきません。

このクレートはそれを測定し、どの組み合わせでも正しく動作します。プレイヤー、サンプラー、エディタ向けです。

```text
                               alike straight lines  equal power  crossfade
the loop of a note              1.00        +0.0 dB      +2.9 dB    +0.0 dB
two sounds that share half      0.71        -0.6 dB      +2.3 dB    +0.0 dB
two chords                     -0.03        -3.0 dB      -0.2 dB    -0.1 dB
two noises                      0.03        -2.7 dB      +0.1 dB    +0.0 dB
```

（列は左から「似ている度合い」「直線」「等電力」「`crossfade`」、行は「1音のループ」「半分を共有する2つの音」「2つのコード」「2つのノイズ」です。）

## 使い方

```sh
cargo add crossfade
```

```rust
// The last samples of one sound and the first ones of the other, with 2 channels.
crossfade::join(&mut end, &start, 2)?;
```

（片方の音の末尾のサンプルともう片方の先頭のサンプル、2チャンネル分。）

結果は `end` に入ります。その前と `start` の後ろはそのまま残ります。つなぎ目のサンプルは、どれも繰り返されも省かれもません。

チャンネルごとに分かれている場合、音が断片で届く場合、あるいは `f32` ではない場合は、`join` を2つの半分に分けたものが使えます。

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

（left[index] * down + next_left[index] * up を右チャンネルでも同様に行う。）

つなぎ目の前にサンプルが分からない場合は、固定の曲線が2つ用意されています。等電力にあたる `Curve::DIFFERENT` と、ほとんど同一の2つの音向けの `Curve::SAME` です。

## 耳に届くもの

2秒のつなぎ目のラウドネスを、両側のラウドネスと、最も離れている点で比べたものです。`ffmpeg` の `ebur128` で測定しました。固定曲線でのつなぎも同じ `ffmpeg` が作っています（`acrossfade` の `tri` と `qsin`）。

| | 似ている度合い | 直線 | 等電力 | `crossfade` |
|---|--:|--:|--:|--:|
| 1音のループ | 1.00 | 0.0 dB | +3.0 dB | 0.0 dB |
| 半分を共有する2テイク | 0.49 | −1.2 dB | +1.8 dB | +0.3 dB |
| 2つのコード | 0.00 | −3.2 dB | +0.4 dB | +0.4 dB |
| 2つのノイズ | 0.01 | −3.1 dB | −0.2 dB | −0.3 dB |
| 2つのノイズ、ステレオ | 0.02 | −2.8 dB | +0.1 dB | 0.0 dB |

48 kHzのステレオを10秒つなぐのに14 ms、20 msつなぐのに27 µsかかります。メモリの確保は行いません。

## できないこと

- つなぎ目の最適な位置を探すことはせず、ビートやトーンを揃えることも行いません。
- 両方の音を同じ音量にすることもしません。片方の音量からもう片方の音量へと移行します。
- つなぎ目ごとに1回だけ測定します。音が始めは似ていて終わりでは似ていない場合、音量が少し動きます。
- 片方の音がもう片方を打ち消す場合（`likeness` が −0.5 未満）、落ち込みは残ります。制限を設けないとゲインが際限なくなるためです。最大のゲインは1.41です。`likeness` が −1 に近い場合は、どちらか一方の音の極性を反転させてください。
- 数サンプルずれた同じ音の2つのコピーは、ミックスされている間、どんな曲線でも空洞のような響きになります。
- 等電力と同じく、フルスケールの2つの音をミックスすると1.0を超えることがあります。`f32` なら何も失われませんが、16ビットに変換する前にリミットする必要があります。
- 20 ms未満の断片では、似ている度合いはわずか数周期分の波から測ることになり、音量は数デシベルずれることがあります。

## 式

`s` と `c` を0から4分の1回転まで進む正弦と余弦、`r` を似ている度合い（サンプルの相関）とすると、ゲインは `c · k` と `s · k` になります。ここで `k = 1 / √(1 + 2 · r · s · c)` です。これは M. Fink、M. Holters、U. Zölzer による *Signal-Matched Power-Complementary Cross-Fading and Dry-Wet Mixing*（DAFx-16、2016年）に基づきます。彼らは両方の音が同じ音量であると仮定しています。片方が電力 `A`、もう片方が `B` だと、最大2.9 dBの誤差が出るため、ここでは電力を `c² · A + s² · B` として片方からもう片方へ移行させます。

```text
k = 1 / √(1 + 2 · r · s · c · √(A · B) / (c² · A + s² · B))
```

同じ音量ならこの式は論文のものと一致し、片方が無音なら等電力と一致します。この部分は論文にはありません。

## 検証方法

- 300回のランダムなつなぎ目を、50桁の精度で計算した式と照合。
- 等電力の曲線を `ffmpeg` のものとサンプル単位で照合。
- 似ている度合いと音量が既知の音を使った2,000回のランダムなつなぎ目： 各フレームが持つべき電力を持つことを確認。
- あらゆるサンプル、無限大や `NaN` も含めて、エラーか数値のどちらかが返り、`NaN` になることは決してないことを確認。

## 最小サポートRustバージョン

Rust 1.88 です。依存クレートはありません。

## コントリビュート

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) を読み、質問には [Discussions](https://github.com/fernandodilland/crossfade/discussions) を使ってください。

## ライセンス

[crossfade](https://github.com/fernandodilland/crossfade) は [MITライセンス](../LICENSE) の下で公開されています。
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
