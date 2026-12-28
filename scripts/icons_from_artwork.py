#!/usr/bin/env python3
"""Build Mero Packer's icon set from Amr's artwork.

The drawing is used whole at every size: 256, 48, 32 and 16, each resampled
down from the original and nothing else done to it. That is his call: at 16 it
is soft, and he chose it over any simplified mark.

The only thing removed is the black field outside the tile's rounded edge,
which is not part of the drawing (see artwork_transparent.py). Inside the tile
nothing changes.

Run from the repository root:

    python3 scripts/icons_from_artwork.py
"""

import os

from PIL import Image, ImageDraw, ImageFont

ARTWORK = "artwork/mero-packer-icon.png"
ICONS = "src-tauri/icons"
PREVIEW = "artwork/icon-sheet.png"
SIZES = (256, 48, 32, 16)

LIGHT = (243, 243, 243)
DARK = (32, 32, 32)


def cuts(source):
    """The four sizes in the .ico, plus 128 for Tauri's PNG set."""
    sizes = set(SIZES) | {128}
    return {size: source.resize((size, size), Image.LANCZOS) for size in sizes}


def write_icons(images):
    os.makedirs(ICONS, exist_ok=True)
    images[256].save(os.path.join(ICONS, "icon.ico"), format="ICO",
                     sizes=[(s, s) for s in SIZES])
    images[256].save(os.path.join(ICONS, "icon.png"))
    images[256].save(os.path.join(ICONS, "128x128@2x.png"))
    images[128].save(os.path.join(ICONS, "128x128.png"))
    images[32].save(os.path.join(ICONS, "32x32.png"))
    images[16].save(os.path.join(ICONS, "16x16.png"))
    images[48].save(os.path.join(ICONS, "48x48.png"))


def font(size):
    for candidate in (
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ):
        if os.path.exists(candidate):
            return ImageFont.truetype(candidate, size)
    return ImageFont.load_default()


def write_sheet(images, path):
    title_font, small = font(15), font(13)
    width, height = 960, 780
    canvas = Image.new("RGB", (width, height), (250, 250, 250))
    draw = ImageDraw.Draw(canvas)
    draw.text((18, 12), "Mero Packer icon - his drawing at 256, 48, 32 and 16,", fill=(20, 20, 20), font=title_font)
    draw.text((18, 32), "cut and nothing else, corners outside the rounded tile transparent", fill=(20, 20, 20), font=title_font)

    left_w = 620

    def strip(top, background, name):
        draw.rectangle([0, top, left_w, top + 200], fill=background)
        colour = (40, 40, 40) if background == LIGHT else (235, 235, 235)
        draw.text((18, top + 10), name, fill=colour, font=small)
        x = 30
        baseline = top + 160
        for size in (16, 32, 48):
            canvas.paste(images[size], (x, baseline - size), images[size])
            draw.text((x, baseline + 10), f"{size}px", fill=colour, font=small)
            x += 150

    strip(64, LIGHT, "Light taskbar")
    strip(268, DARK, "Dark taskbar")

    big = images[256]
    draw.rectangle([left_w, 64, width, 264], fill=LIGHT)
    canvas.paste(big, (left_w + 30, 74), big)
    draw.text((left_w + 300, 150), "256px", fill=(40, 40, 40), font=small)
    draw.text((left_w + 300, 172), "light", fill=(110, 110, 110), font=small)

    draw.rectangle([left_w, 268, width, 468], fill=DARK)
    canvas.paste(big, (left_w + 30, 278), big)
    draw.text((left_w + 300, 354), "256px", fill=(235, 235, 235), font=small)
    draw.text((left_w + 300, 376), "dark", fill=(160, 160, 160), font=small)

    draw.rectangle([0, 480, width, height], fill=(228, 228, 228))
    draw.text((18, 492), "Zoomed with no smoothing, so you see the real pixels", fill=(40, 40, 40), font=small)
    x = 24
    for size, factor in ((16, 6), (32, 4), (48, 3)):
        zoom = images[size].resize((size * factor, size * factor), Image.NEAREST)
        canvas.paste(zoom, (x, 522), zoom)
        draw.text((x, 526 + size * factor), f"{size}px x{factor}", fill=(40, 40, 40), font=small)
        x += size * factor + 34

    canvas.save(path)


def main():
    source = Image.open(ARTWORK).convert("RGBA")
    images = cuts(source)
    write_icons(images)
    write_sheet(images, PREVIEW)
    print(f"icons written to {ICONS}, sheet at {PREVIEW}")


if __name__ == "__main__":
    main()
