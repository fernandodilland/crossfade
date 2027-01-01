# crossfade

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![crates.io downloads](https://img.shields.io/crates/d/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![docs.rs](https://img.shields.io/docsrs/crossfade?style=social&logo=docsdotrs)](https://docs.rs/crossfade)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/crossfade/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/crossfade/actions/workflows/ci.yml)

Verbindet zwei Klänge ohne Lautstärkeeinbruch oder -sprung: misst, wie ähnlich sie einander sind, und leitet daraus die Kurve des Crossfades ab.

Beim Übergang von einem Klang zu einem anderen geht der erste herunter, während der zweite hochgeht. Keine feste Kurve passt auf alles:

- Mit **geraden Linien** haben zwei Lieder in der Mitte einen Einbruch von 3 dB.
- Mit **Equal Power** hat die Schleife einer Note einen Sprung von 3 dB.
- Was dazwischen liegt, wie zwei Takes desselben Orts, liegt mit beiden daneben.

Dieses Crate misst es und trifft bei allen zu. Es ist für Player, Sampler und Editoren gedacht.

```text
                               alike straight lines  equal power  crossfade
the loop of a note              1.00        +0.0 dB      +2.9 dB    +0.0 dB
two sounds that share half      0.71        -0.6 dB      +2.3 dB    +0.0 dB
two chords                     -0.03        -3.0 dB      -0.2 dB    -0.1 dB
two noises                      0.03        -2.7 dB      +0.1 dB    +0.0 dB
```

## Verwendung

```sh
cargo add crossfade
```

```rust
// The last samples of one sound and the first ones of the other, with 2 channels.
crossfade::join(&mut end, &start, 2)?;
```

Das Ergebnis steht in `end`. Was davor und was nach `start` liegt, bleibt unverändert: Kein Sample der Verbindung wird wiederholt oder ausgelassen.

Wenn die Kanäle getrennt vorliegen, die Klänge in Stücken kommen oder sie nicht im Format `f32` sind, gibt es die beiden Hälften von `join`:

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

Wenn die Samples vor der Verbindung noch nicht bekannt sind, gibt es zwei feste Kurven: `Curve::DIFFERENT`, die von Equal Power, und `Curve::SAME`, für zwei Klänge, die fast identisch sind.

## Was das Ohr bekommt

Die Lautheit bei einer Verbindung von 2 Sekunden, verglichen mit der beider Seiten, an der Stelle, an der sie am weitesten davon abweicht. Gemessen wurde mit dem `ebur128` von `ffmpeg`, das auch die Verbindungen mit festen Kurven erstellt hat (`acrossfade` mit `tri` und `qsin`):

| | Ähnlichkeit | Gerade Linien | Equal Power | `crossfade` |
|---|--:|--:|--:|--:|
| Die Schleife einer Note | 1.00 | 0.0 dB | +3.0 dB | 0.0 dB |
| Zwei Takes, die die Hälfte teilen | 0.49 | −1.2 dB | +1.8 dB | +0.3 dB |
| Zwei Akkorde | 0.00 | −3.2 dB | +0.4 dB | +0.4 dB |
| Zwei Rauschsignale | 0.01 | −3.1 dB | −0.2 dB | −0.3 dB |
| Zwei Rauschsignale, in Stereo | 0.02 | −2.8 dB | +0.1 dB | 0.0 dB |

Das Verbinden von 10 Sekunden Stereo bei 48 kHz dauert 14 ms, und 20 ms dauern 27 µs. Es alloziert keinen Speicher.

## Was es nicht tut

- Es sucht nicht die beste Verbindungsstelle und richtet keine Beats oder Töne aus.
- Es macht die beiden Klänge nicht gleich laut: Es geht von der Lautstärke des einen zu der des anderen über.
- Es misst einmal pro Verbindung. Wenn die Klänge am Anfang ähnlich sind und am Ende nicht, bewegt sich die Lautstärke ein wenig.
- Wenn ein Klang den anderen auslöscht (`likeness` unter −0.5), bleibt ein Einbruch, denn ohne Grenze hätten die Verstärkungen kein Ende. Die höchste Verstärkung ist 1.41. Liegt sie nahe
  −1, drehe einen von beiden um.
- Zwei Kopien eines Klangs, einige Samples versetzt, klingen mit jeder Kurve hohl, solange sie gemischt sind.
- Wie bei Equal Power kann die Mischung zweier Klänge bei voller Aussteuerung über 1.0 hinausgehen. Mit `f32` geht nichts verloren, aber sie muss begrenzt werden, bevor sie auf 16 Bit konvertiert wird.
- Bei Stücken unter 20 ms beruht die Ähnlichkeit auf sehr wenigen Wellen, und die Lautstärke kann um einige Dezibel danebenliegen.

## Die Formel

Mit `s` und `c` als Sinus und Kosinus, die von 0 bis zu einer Vierteldrehung laufen, und `r` als Ähnlichkeit (die Korrelation der Samples), sind die Verstärkungen `c · k` und `s · k`, mit
`k = 1 / √(1 + 2 · r · s · c)`. Sie stammt von M. Fink, M. Holters und U. Zölzer, *Signal-Matched Power-Complementary Cross-Fading and Dry-Wet Mixing*, DAFx-16, 2016. Die Autoren nehmen an, dass beide
Klänge gleich laut sind. Hat der eine die Leistung `A` und der andere `B`, verursacht das einen Fehler von bis zu 2.9 dB; deshalb geht die Leistung hier vom einen zum anderen über, nämlich als `c² · A + s² · B`:

```text
k = 1 / √(1 + 2 · r · s · c · √(A · B) / (c² · A + s² · B))
```

Bei gleicher Lautstärke ist es die Formel aus dem Artikel, und wenn der eine stumm ist, ergibt sich Equal Power. Dieser Teil stammt nicht aus dem Artikel.

## Wie es geprüft wurde

- 300 zufällige Verbindungen gegen die Formel, mit 50 Stellen berechnet.
- Die Kurve von Equal Power gegen die von `ffmpeg`, Sample für Sample.
- 2.000 zufällige Verbindungen von Klängen mit bekannter Ähnlichkeit und Lautstärke: Jeder Frame hat die Leistung, die er haben sollte.
- Beliebige Samples, auch unendliche und `NaN`: Es gibt einen Fehler oder eine Zahl, und nie ein `NaN`.

## Minimal unterstützte Rust-Version

Rust 1.88. Es gibt keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md), und benutze für Fragen die
[Discussions](https://github.com/fernandodilland/crossfade/discussions).

## Lizenz

[crossfade](https://github.com/fernandodilland/crossfade) ist unter der [MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
