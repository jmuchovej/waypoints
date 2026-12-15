#!/usr/bin/env nu
# SPDX-FileCopyrightText: 2026 John Muchovej
# SPDX-License-Identifier: AGPL-3.0-or-later

# Keys the screen out of a Mockuuups device-frame export.
#
#   alpha-key.nu exports/<device>/<colorway>.png [--out <path>] [--ring 3]
#
# Mockuuups fills the screen with opaque black, so the frame is exported over a
# white screen background and the white is removed here, in two passes:
#
# 1. A flood fill from the screen's center finds the pure-white interior. Never
#    key by color — the bezel highlights are also pure white.
# 2. The screen edge is anti-aliased against that white, so on a thin ring just
#    outside the interior each pixel is treated as bezel color over a white
#    matte and un-matted: alpha = 1 - min(r,g,b), color = (c - min) / (1 - min).
#    Without this the edge keeps a pale halo.
#
# Prints the screen rect and corner radius, which is what `lib/devices.typ`
# records for the device.

def main [
  export: path       # the un-keyed export, e.g. exports/apple-iphone-17-pro/silver.png
  --out (-o): path   # the keyed frame; default: <device>.png beside this script
  --ring: int = 3    # width of the edge band to un-matte, in pixels
]: nothing -> record {
  let device = $export | path dirname | path basename

  let out = $out | default ($env.FILE_PWD | path join $"($device).png")

  let tmp = mktemp -d

  let t = $tmp | path join ($export | path parse | get stem)

  let mask = $"($t)-mask.png"

  let ring = $"($t)-ring.png"

  let size = ^magick identify -format "%w %h" $export | split row " " | into int

  let w = $size.0

  let h = $size.1

  # The screen mask (white = screen), and the ring just outside it.
  (^magick $export -alpha off -fuzz 0% -fill "#FF0000"
    -draw $"color ($w // 2),($h // 2) floodfill"
    -fill black +opaque "#FF0000" -fill white -opaque "#FF0000" $mask)

  (^magick $mask -morphology Dilate $"Disk:($ring)"
    "(" $mask -negate ")" -compose Multiply -composite $ring)

  # Remove the white matte everywhere, then keep it only on the ring.
  ^magick $export -alpha extract $"($t)-alpha.png"

  ^magick $export -alpha off -separate -evaluate-sequence Min $"($t)-min.png"

  ^magick $"($t)-min.png" -negate $"($t)-alpha-unmatted.png"

  ^magick $export -alpha off $"($t)-min.png" -fx "(u-v)/max(1-v,0.004)" $"($t)-rgb-unmatted.png"

  ^magick $export -alpha off $"($t)-rgb-unmatted.png" $ring -composite $"($t)-rgb.png"

  (^magick $"($t)-alpha.png"
    "(" $"($t)-alpha.png" $"($t)-alpha-unmatted.png" -compose Darken -composite ")" $ring -composite
    "(" $mask -negate ")" -compose Multiply -composite $"($t)-alpha-out.png")

  ^magick $"($t)-rgb.png" $"($t)-alpha-out.png" -compose CopyOpacity -composite $out

  # The mask's bounding box is the screen rect.
  let screen = ^magick $mask -format "%@" info: | parse "{w}x{h}+{x}+{y}" | first | into int w h x y

  # The corner radius is the largest whose rounded clip of the screen rect
  # covers the whole hole: the keyed frame's under-half-alpha pixels joined to
  # its center, so the clear pixels past the body's own corners stay out. A
  # larger one shows backdrop in a corner.
  let hole = $"($t)-hole.png"

  (^magick $"($t)-alpha-out.png" -threshold 50% -negate
    -fill gray50 -draw $"color ($w // 2),($h // 2) floodfill"
    -fill black +opaque gray50 -fill white -opaque gray50
    -crop $"($screen.w)x($screen.h)+($screen.x)+($screen.y)" +repage $hole)

  let uncovered = {|r: int|
    (^magick $hole
      "(" -size $"($screen.w)x($screen.h)" xc:white +antialias -fill black
        -draw $"roundrectangle 0,0 ($screen.w - 1),($screen.h - 1) ($r),($r)" ")"
      -compose Multiply -composite -format "%[fx:mean*w*h]" info:)
    | into float
    | math round
    | into int
  }

  mut radius = 0

  mut over = ([$screen.w $screen.h] | math min) // 2

  while $over - $radius > 1 {
    let r = ($radius + $over) // 2

    if (do $uncovered $r) == 0 { $radius = $r } else { $over = $r }
  }

  rm -r $tmp

  {
    frame: $out
    export: $"($w)x($h)"
    screen: $"($screen.w)x($screen.h) at ($screen.x),($screen.y)"
    radius: $radius
  }
}
