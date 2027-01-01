# crossfade

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![crates.io downloads](https://img.shields.io/crates/d/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![docs.rs](https://img.shields.io/docsrs/crossfade?style=social&logo=docsdotrs)](https://docs.rs/crossfade)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/crossfade/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/crossfade/actions/workflows/ci.yml)

Une dois sons sem queda nem salto no volume: mede o quanto eles são parecidos e, a partir disso, obtém a curva da transição (crossfade).

Para ir de um som a outro, o primeiro desce enquanto o segundo sobe. Nenhuma curva fixa serve para tudo:

- Com **retas**, duas canções têm uma queda de 3 dB no meio.
- Com **igual potência**, o loop de uma nota tem um salto de 3 dB.
- O que está no meio, como duas tomadas do mesmo lugar, fica errado com ambas.

Esta crate mede isso e acerta com todas. Ela é para players, samplers e editores.

```text
                               alike straight lines  equal power  crossfade
the loop of a note              1.00        +0.0 dB      +2.9 dB    +0.0 dB
two sounds that share half      0.71        -0.6 dB      +2.3 dB    +0.0 dB
two chords                     -0.03        -3.0 dB      -0.2 dB    -0.1 dB
two noises                      0.03        -2.7 dB      +0.1 dB    +0.0 dB
```

(O loop de uma nota, dois sons que compartilham metade, dois acordes e dois ruídos; semelhantes, retas, igual potência e crossfade, em dB.)

## Uso

```sh
cargo add crossfade
```

```rust
// The last samples of one sound and the first ones of the other, with 2 channels.
crossfade::join(&mut end, &start, 2)?;
```

(Os últimos samples de um som e os primeiros do outro, com 2 canais.)

O resultado fica em `end`. O que vem antes dele e depois de `start` permanece como está: nenhum sample da emenda é repetido nem deixado de fora.

Se cada canal está separado, ou os sons vêm em pedaços, ou não são `f32`, há as duas metades de `join`:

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

(left[index] * down + next_left[index] * up, e o mesmo para o canal direito.)

Se os samples não são conhecidos antes da emenda, há duas curvas fixas: `Curve::DIFFERENT`, que é a de igual potência, e `Curve::SAME`, para dois sons que são quase o mesmo.

## O que o ouvido recebe

A sonoridade numa emenda de 2 segundos, comparada com a de ambos os lados, no ponto em que ela mais se afasta desta. Foi medida com o `ebur128` do `ffmpeg`, que também fez as emendas com curvas fixas (`acrossfade` com `tri` e `qsin`):

| | Semelhantes | Retas | Igual potência | `crossfade` |
|---|--:|--:|--:|--:|
| O loop de uma nota | 1,00 | 0,0 dB | +3,0 dB | 0,0 dB |
| Duas tomadas que compartilham metade | 0,49 | −1,2 dB | +1,8 dB | +0,3 dB |
| Dois acordes | 0,00 | −3,2 dB | +0,4 dB | +0,4 dB |
| Dois ruídos | 0,01 | −3,1 dB | −0,2 dB | −0,3 dB |
| Dois ruídos, em estéreo | 0,02 | −2,8 dB | +0,1 dB | 0,0 dB |

Emendar 10 segundos de estéreo a 48 kHz leva 14 ms, e 20 ms levam 27 µs. Não aloca memória.

## O que ela não faz

- Ela não procura o melhor lugar para emendar, nem alinha batidas ou tons.
- Ela não iguala o volume dos dois sons: vai do volume de um ao volume do outro.
- Ela mede uma vez por emenda. Se os sons são parecidos no começo e não no fim, o volume se move um pouco.
- Se um som cancela o outro (`likeness` abaixo de −0,5), ainda há uma queda, porque sem um limite os ganhos não teriam fim. O ganho máximo é 1,41. Se está perto de −1, inverta a polaridade de um deles.
- Duas cópias de um som separadas por alguns samples soam ocas enquanto estão misturadas, com qualquer curva.
- Como com igual potência, a mistura de dois sons em escala máxima pode passar de 1,0. Com `f32` nada se perde, mas é preciso limitar antes de converter para 16 bits.
- Com pedaços de menos de 20 ms, a semelhança se baseia em pouquíssimas ondas, e o volume pode desviar alguns decibéis.

## A fórmula

Com `s` e `c` o seno e o cosseno que vão de 0 a um quarto de volta, e `r` a semelhança (a correlação dos samples), os ganhos são `c · k` e `s · k`, com
`k = 1 / √(1 + 2 · r · s · c)`. É de M. Fink, M. Holters e U. Zölzer, *Signal-Matched Power-Complementary Cross-Fading and Dry-Wet Mixing*, DAFx-16, 2016. Eles supõem que os dois
sons têm o mesmo volume. Se um tem potência `A` e o outro `B`, isso dá um erro de até 2,9 dB, então aqui a potência vai de um ao outro, como `c² · A + s² · B`:

```text
k = 1 / √(1 + 2 · r · s · c · √(A · B) / (c² · A + s² · B))
```

Com o mesmo volume é a fórmula do artigo, e se um está em silêncio é a de igual potência. Essa parte não é do artigo.

## Como foi verificado

- 300 emendas aleatórias contra a fórmula calculada com 50 dígitos.
- A curva de igual potência contra a do `ffmpeg`, sample por sample.
- 2.000 emendas aleatórias de sons com semelhança e volume conhecidos: cada quadro tem a potência que deve ter.
- Samples quaisquer, inclusive infinitos e `NaN`: há um erro ou um número, e nunca um `NaN`.

## Versão mínima suportada do Rust

Rust 1.88. Não há dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia
[CONTRIBUTING.md](../CONTRIBUTING.md) primeiro, e use
[Discussões](https://github.com/fernandodilland/crossfade/discussions) para perguntas.

## Licença

[crossfade](https://github.com/fernandodilland/crossfade) é lançado sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
