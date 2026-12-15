// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

#import "@preview/typewind:0.2.0": *

#let fills = (
  light: (
    SW: pink-400,
    "SW→NW": pink-50,
    NW: pink-50,
    "NW→SE": pink-50,
    SE: pink-50,
    NE: pink-50,
  ),
  dark: (
    SW: pink-400,
    "SW→NW": pink-50,
    NW: pink-50,
    "NW→SE": pink-50,
    SE: pink-50,
    NE: pink-50,
  ),
  mono: (
    SW: white,
    "SW→NW": white.transparentize(50%),
    NW: white.transparentize(50%),
    "NW→SE": white.transparentize(50%),
    SE: white.transparentize(50%),
    NE: white.transparentize(50%),
  ),
)

#let app = (
  background-inner: pink-900,
  background-outer: pink-800,
)
