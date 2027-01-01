# crossfade

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![crates.io downloads](https://img.shields.io/crates/d/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![docs.rs](https://img.shields.io/docsrs/crossfade?style=social&logo=docsdotrs)](https://docs.rs/crossfade)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/crossfade/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/crossfade/actions/workflows/ci.yml)

Joint deux sons sans creux ni saut de volume : mesure leur ressemblance et en déduit la courbe du fondu enchaîné.

Pour passer d'un son à un autre, le premier descend pendant que le second monte. Aucune courbe fixe ne convient à tout :

- Avec des **droites**, deux morceaux présentent un creux de 3 dB au milieu.
- Avec l'**égal puissance**, la boucle d'une note présente un saut de 3 dB.
- Ce qui se situe entre les deux, comme deux prises du même endroit, est faux avec l'une comme avec l'autre.

Cette crate le mesure et convient à tous les cas. Elle s'adresse aux lecteurs, samplers et éditeurs.

```text
                               alike straight lines  equal power  crossfade
the loop of a note              1.00        +0.0 dB      +2.9 dB    +0.0 dB
two sounds that share half      0.71        -0.6 dB      +2.3 dB    +0.0 dB
two chords                     -0.03        -3.0 dB      -0.2 dB    -0.1 dB
two noises                      0.03        -2.7 dB      +0.1 dB    +0.0 dB
```

(Les colonnes sont : ressemblance, droites, égal puissance, fondu enchaîné. Les lignes : la boucle d'une note ; deux sons qui se chevauchent de moitié ; deux accords ; deux bruits.)

## Utilisation

```sh
cargo add crossfade
```

```rust
// The last samples of one sound and the first ones of the other, with 2 channels.
crossfade::join(&mut end, &start, 2)?;
```

(Le commentaire dit : les derniers échantillons d'un son et les premiers de l'autre, avec 2 canaux.)

Le résultat est dans `end`. Ce qui précède et ce qui suit `start` reste tel quel : aucun échantillon de la jonction n'est répété ni omis.

Si chaque canal est séparé, ou si les sons arrivent par morceaux, ou s'ils ne sont pas en `f32`, il existe les deux moitiés de `join` :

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

(Le dernier commentaire dit : left[index] * down + next_left[index] * up, et pareil pour la droite.)

Si les échantillons ne sont pas connus avant la jonction, il existe deux courbes fixes : `Curve::DIFFERENT`, qui est celle de l'égal puissance, et `Curve::SAME`, pour deux sons quasi identiques.

## Ce que perçoit l'oreille

Le volume sonore dans une jonction de 2 secondes, comparé à celui des deux côtés, là où il s'en écarte le plus. Il a été mesuré avec le `ebur128` de `ffmpeg`, qui a aussi fait les jonctions à courbes fixes (`acrossfade` avec `tri` et `qsin`) :

| | Ressemblance | Droites | Égal puissance | `crossfade` |
|---|--:|--:|--:|--:|
| La boucle d'une note | 1.00 | 0.0 dB | +3.0 dB | 0.0 dB |
| Deux prises qui se chevauchent de moitié | 0.49 | −1.2 dB | +1.8 dB | +0.3 dB |
| Deux accords | 0.00 | −3.2 dB | +0.4 dB | +0.4 dB |
| Deux bruits | 0.01 | −3.1 dB | −0.2 dB | −0.3 dB |
| Deux bruits, en stéréo | 0.02 | −2.8 dB | +0.1 dB | 0.0 dB |

Joindre 10 secondes de stéréo à 48 kHz prend 14 ms, et 20 ms prennent 27 µs. Aucune mémoire n'est allouée.

## Ce qu'il ne fait pas

- Il ne cherche pas le meilleur endroit pour joindre, et n'aligne ni les temps ni les tonalités.
- Il ne rend pas les deux sons également forts : il passe du volume de l'un au volume de l'autre.
- Il mesure une fois par jonction. Si les sons se ressemblent au début et plus à la fin, le volume bouge un peu.
- Si un son annule l'autre (`likeness` sous −0.5), il reste un creux, car sans limite les gains n'auraient pas de fin. Le gain maximal est de 1.41. S'il est proche de −1, inversez l'un des deux.
- Deux copies d'un son décalées de quelques échantillons sonnent creux pendant le mélange, avec n'importe quelle courbe.
- Comme avec l'égal puissance, le mélange de deux sons à pleine échelle peut dépasser 1.0. Avec du `f32` rien n'est perdu, mais il faut limiter avant la conversion en 16 bits.
- Avec des morceaux de moins de 20 ms, la ressemblance repose sur très peu d'ondes, et le volume peut être décalé de quelques décibels.

## La formule

Avec `s` et `c` le sinus et le cosinus qui parcourent 0 à un quart de tour, et `r` la ressemblance (la corrélation des échantillons), les gains sont `c · k` et `s · k`, avec `k = 1 / √(1 + 2 · r · s · c)`. Elle vient de M. Fink, M. Holters et U. Zölzer, *Signal-Matched Power-Complementary Cross-Fading and Dry-Wet Mixing*, DAFx-16, 2016. Ils supposent que les deux sons sont également forts. Si l'un a une puissance de `A` et l'autre de `B`, cela fait une erreur allant jusqu'à 2.9 dB ; aussi ici la puissance passe de l'un à l'autre, comme `c² · A + s² · B` :

```text
k = 1 / √(1 + 2 · r · s · c · √(A · B) / (c² · A + s² · B))
```

À volume égal, c'est la formule de l'article ; et si l'un est silencieux, c'est l'égal puissance. Cette partie ne vient pas de l'article.

## Comment ça a été vérifié

- 300 jonctions aléatoires contre la formule calculée avec 50 chiffres.
- La courbe d'égal puissance contre celle de `ffmpeg`, échantillon par échantillon.
- 2 000 jonctions aléatoires de sons de ressemblance et de volume connus : chaque trame a la puissance attendue.
- Des échantillons quelconques, y compris infinis et `NaN` : il y a une erreur ou un nombre, jamais un `NaN`.

## Version minimale de Rust prise en charge

Rust 1.88. Aucune dépendance.

## Contribuer

Les rapports de bug, idées et pull requests sont bienvenus. Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez
[Discussions](https://github.com/fernandodilland/crossfade/discussions) pour les questions.

## Licence

[crossfade](https://github.com/fernandodilland/crossfade) est publié sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
