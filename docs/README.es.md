# crossfade

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![crates.io downloads](https://img.shields.io/crates/d/crossfade?style=social&logo=rust)](https://crates.io/crates/crossfade)
[![docs.rs](https://img.shields.io/docsrs/crossfade?style=social&logo=docsdotrs)](https://docs.rs/crossfade)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/crossfade/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/crossfade/actions/workflows/ci.yml)

Une dos sonidos sin que el volumen se hunda ni brinque: mide cuánto se parecen, y de ahí saca la curva con la que uno baja y el otro sube.

Para pasar de un sonido a otro se baja uno mientras sube el otro. Ninguna curva fija sirve para cualquier caso:

- Con **rectas**, dos canciones se hunden 3 dB a la mitad.
- Con **potencia igual**, la vuelta de una nota brinca 3 dB.
- Lo que está en medio, como dos tomas del mismo lugar, sale mal con las dos.

Esta librería lo mide y acierta con todos. Es para reproductores, samplers y editores.

```text
                            parecido          recta   pot. igual  crossfade
la vuelta de una nota           1.00        +0.0 dB      +2.9 dB    +0.0 dB
dos sonidos, mitad en común     0.71        -0.6 dB      +2.3 dB    +0.0 dB
dos acordes                    -0.03        -3.0 dB      -0.2 dB    -0.1 dB
dos ruidos                      0.03        -2.7 dB      +0.1 dB    +0.0 dB
```

## Uso

```sh
cargo add crossfade
```

```rust
// Las últimas muestras de un sonido y las primeras del otro, con 2 canales.
crossfade::join(&mut end, &start, 2)?;
```

El resultado queda en `end`. Lo que va antes, y lo que va después de `start`, se queda como está: ninguna muestra se repite ni falta.

Si cada canal va aparte, si los sonidos llegan a pedazos o si no son `f32`, están las dos mitades de `join`:

```rust
use crossfade::Overlap;

let mut overlap = Overlap::new();
overlap.add(&left, &next_left)?;
overlap.add(&right, &next_right)?;

let curve = overlap.curve();
for index in 0..frames {
    let (down, up) = curve.gains(index, frames);
    // left[index] * down + next_left[index] * up, y lo mismo con el derecho.
}
```

Si las muestras no se conocen antes de unir, hay dos curvas fijas: `Curve::DIFFERENT`, que es la de potencia igual, y `Curve::SAME`, para dos sonidos casi iguales.

## Lo que se oye

El volumen en una unión de 2 segundos, contra el de los dos lados, donde más se aleja. Se midió con el `ebur128` de `ffmpeg`, que también hizo las uniones con curvas fijas
(`acrossfade` con `tri` y `qsin`):

| | Parecido | Rectas | Potencia igual | `crossfade` |
|---|--:|--:|--:|--:|
| La vuelta de una nota | 1.00 | 0.0 dB | +3.0 dB | 0.0 dB |
| Dos tomas con la mitad en común | 0.49 | −1.2 dB | +1.8 dB | +0.3 dB |
| Dos acordes | 0.00 | −3.2 dB | +0.4 dB | +0.4 dB |
| Dos ruidos | 0.01 | −3.1 dB | −0.2 dB | −0.3 dB |
| Dos ruidos, estéreo | 0.02 | −2.8 dB | +0.1 dB | 0.0 dB |

Unir 10 segundos en estéreo a 48 kHz toma 14 ms, y 20 ms toman 27 µs. No pide memoria.

## Qué no hace

- No busca el mejor lugar para unir, y no alinea golpes ni tonos.
- No iguala el volumen de los dos: pasa del volumen de uno al del otro.
- Mide una vez por unión. Si los sonidos se parecen al principio y no al final, el volumen se mueve un poco.
- Si un sonido cancela al otro (`likeness` menor que −0.5), queda un hundimiento, porque sin un tope las ganancias no tendrían fin. La ganancia más alta es 1.41. Si está cerca de −1, conviene
  voltear uno de los dos.
- Dos copias de un sonido corridas unas muestras suenan huecas mientras se mezclan, con cualquier curva.
- Como con potencia igual, la mezcla de dos sonidos a tope puede pasar de 1.0. En `f32` no se pierde nada, pero hay que limitarla antes de pasarla a 16 bits.
- Con tramos de menos de 20 ms, el parecido sale de muy pocas ondas, y el volumen puede fallar por algunos decibeles.

## La fórmula

Con `s` y `c` el seno y el coseno que van de 0 a un cuarto de vuelta, y `r` el parecido (la correlación de las muestras), las ganancias son `c · k` y `s · k`, con
`k = 1 / √(1 + 2 · r · s · c)`. Es de M. Fink, M. Holters y U. Zölzer, *Signal-Matched Power-Complementary Cross-Fading and Dry-Wet Mixing*, DAFx-16, 2016. Suponen que los dos suenan igual de
fuerte. Si uno tiene una potencia `A` y el otro `B`, eso falla hasta por 2.9 dB, así que aquí la potencia pasa de una a otra, como `c² · A + s² · B`:

```text
k = 1 / √(1 + 2 · r · s · c · √(A · B) / (c² · A + s² · B))
```

Con el mismo volumen es la fórmula del artículo, y con uno en silencio es potencia igual. Esa parte no viene del artículo.

## Cómo se comprobó

- 300 uniones al azar contra la fórmula calculada con 50 dígitos.
- La curva de potencia igual contra la de `ffmpeg`, muestra por muestra.
- 2,000 uniones al azar de sonidos con parecido y volumen conocidos: cada cuadro tiene la potencia que debe.
- Cualquier muestra, también infinitos y `NaN`: sale un error o un número, y nunca un `NaN`.

## Versión mínima de Rust

Rust 1.88. No tiene dependencias.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/crossfade/discussions) para las preguntas.

## Licencia

[crossfade](https://github.com/fernandodilland/crossfade) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
