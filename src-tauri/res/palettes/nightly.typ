// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

#import "@preview/typewind:0.2.0": *

#let fills = (
  light: (
    SW: violet-400,
    "SW→NW": violet-400,
    NW: violet-400,
    "NW→SE": violet-50,
    SE: violet-50,
    NE: violet-50,
  ),
  dark: (
    SW: violet-400,
    "SW→NW": violet-400,
    NW: violet-400,
    "NW→SE": violet-50,
    SE: violet-50,
    NE: violet-50,
  ),
  mono: (
    SW: white,
    "SW→NW": white,
    NW: white,
    "NW→SE": white.transparentize(50%),
    SE: white.transparentize(50%),
    NE: white.transparentize(50%),
  ),
)

#let app = (
  background-inner: violet-900,
  background-outer: violet-800,
)
