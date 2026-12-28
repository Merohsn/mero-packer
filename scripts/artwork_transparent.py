#!/usr/bin/env python3
"""Derive the transparent-corner PNG from Amr's artwork.

His drawing fills a white rounded tile on a black field. The black is the space
around the tile, not part of the drawing, so it is dropped: everything outside
the tile's rounded edge becomes transparent and nothing inside the tile changes.

The corner radius is measured from the artwork itself by fitting the edge, so
the rounded mask follows his tile rather than a guessed shape. The result is
checked by compositing it back onto black: the corners should return to the
original pixels, which is what shows nothing inside the tile was touched.

Run from the repository root:

    python3 scripts/artwork_transparent.py
"""

import math

from PIL import Image, ImageChops, ImageDraw, ImageStat

SOURCE = "artwork/mero-packer-icon.jpg"
OUTPUT = "artwork/mero-packer-icon.png"
SUPERSAMPLE = 4
EDGE = 128


def tile_bounds(grey):
    """Bounding box of the bright tile against the dark field."""
    width, height = grey.size
    pixels = grey.load()
    left, top, right, bottom = width, height, 0, 0
    for y in range(height):
        for x in range(width):
            if pixels[x, y] >= EDGE:
                left = min(left, x)
                right = max(right, x)
                top = min(top, y)
                bottom = max(bottom, y)
    return left, top, right + 1, bottom + 1


def corner_radius(grey, box):
    """Least-squares fit of the rounded corner against the artwork's own edge."""
    left, top, right, bottom = box
    pixels = grey.load()

    def first_x(y):
        x = left
        while x < right and pixels[x, y] < EDGE:
            x += 1
        return x - left

    def first_y(x):
        y = top
        while y < bottom and pixels[x, y] < EDGE:
            y += 1
        return y - top

    span = min(240, (right - left) // 3, (bottom - top) // 3)
    best = None
    for candidate in range(span, span * 2):
        error, count = 0.0, 0
        for offset in range(6, span, 3):
            predicted = candidate - math.sqrt(max(0.0, 2 * candidate * offset - offset * offset))
            error += (predicted - first_x(offset)) ** 2
            error += (predicted - first_y(offset)) ** 2
            count += 2
        score = error / count
        if best is None or score < best[1]:
            best = (candidate, score)
    return best


def main():
    source = Image.open(SOURCE).convert("RGB")
    grey = source.convert("L")
    box = tile_bounds(grey)
    radius, fit = corner_radius(grey, box)
    left, top, right, bottom = box
    width, height = right - left, bottom - top
    print(f"tile {width}x{height} at {left},{top}; corner radius {radius} (fit {fit:.2f})")

    scale = SUPERSAMPLE
    mask = Image.new("L", (width * scale, height * scale), 0)
    ImageDraw.Draw(mask).rounded_rectangle(
        [0, 0, mask.width - 1, mask.height - 1], radius=radius * scale, fill=255
    )
    mask = mask.resize((width, height), Image.LANCZOS)

    alpha = Image.new("L", source.size, 0)
    alpha.paste(mask, (left, top))

    # Where the tile fades out, carry the tile's own white into the colour so a
    # smaller cut never pulls a dark fringe in from the field it replaced.
    tile_white = grey.getpixel((left + width // 2, top + 3))
    white = Image.new("RGB", source.size, (tile_white, tile_white, tile_white))
    artwork = Image.composite(source, white, alpha).convert("RGBA")
    artwork.putalpha(alpha)
    artwork.save(OUTPUT)

    check = Image.new("RGB", source.size, (0, 0, 0))
    check.paste(artwork, (0, 0), artwork)
    diff = ImageChops.difference(check, source)
    corner = 320
    boxes = [
        (0, 0, corner, corner),
        (source.width - corner, 0, source.width, corner),
        (0, source.height - corner, corner, source.height),
        (source.width - corner, source.height - corner, source.width, source.height),
    ]
    worst = max(max(e[1] for e in ImageStat.Stat(diff.crop(b)).extrema) for b in boxes)
    mean = sum(ImageStat.Stat(diff).mean) / 3
    print(f"back on black: corner max difference {worst}, whole-image mean {mean:.3f}")
    print(f"written {OUTPUT}")


if __name__ == "__main__":
    main()
