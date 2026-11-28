// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

#import "@preview/typewind:0.2.0": *

#let fills = (
  light: (
    SW: pink-400,
    "SW→NW": mist-800,
    NW: violet-400,
    "NW→SE": mist-800,
    SE: sky-400,
    NE: emerald-400,
  ),
  dark: (
    SW: pink-400,
    "SW→NW": mist-200,
    NW: violet-400,
    "NW→SE": mist-200,
    SE: sky-400,
    NE: emerald-400,
  ),
  mono: (
    SW: white,
    "SW→NW": white,
    NW: white,
    "NW→SE": white,
    SE: white,
    NE: white,
  ),
)

#let app = (
  background-inner: mist-700,
  background-outer: mist-600,
)
