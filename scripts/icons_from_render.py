"""Turn the supplied render into Mero Packer's icon set.

The artwork is a photo-real render on a white rounded plate with black outside
it. The black has to go, the edge has to stay clean, and every size has to come
down from the 1752 original with a good filter.

Nothing here redraws or smooths the artwork: it cuts the outside away and
downsamples, once per size, with Lanczos in premultiplied alpha so no dark or
white fringe is left along the curve.
"""

import sys
from collections import deque

import numpy as np
from PIL import Image

SOURCE = "/downloads/92924-2f90728f-087875ea.jpg"
OUT = "/workspace/icon-build"

SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]


def outside_mask(rgb: np.ndarray, black_level: int = 34) -> np.ndarray:
    """The black region that surrounds the plate, found by flood fill from the
    four corners so the dark parts of the artwork itself are never touched."""
    height, width, _ = rgb.shape
    dark = rgb.max(axis=2) <= black_level

    seen = np.zeros((height, width), dtype=bool)
    queue = deque()
    for x, y in (
        (0, 0),
        (width - 1, 0),
        (0, height - 1),
        (width - 1, height - 1),
    ):
        if dark[y, x] and not seen[y, x]:
            seen[y, x] = True
            queue.append((x, y))

    while queue:
        x, y = queue.popleft()
        for nx, ny in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
            if 0 <= nx < width and 0 <= ny < height and dark[ny, nx] and not seen[ny, nx]:
                seen[ny, nx] = True
                queue.append((nx, ny))

    return seen


def erode(mask: np.ndarray, steps: int = 1) -> np.ndarray:
    """Pull the opaque area in by a pixel, which drops the anti-aliased dark rim
    that sits between the plate and the black surround."""
    result = mask.copy()
    for _ in range(steps):
        shifted = result.copy()
        shifted[1:, :] &= result[:-1, :]
        shifted[:-1, :] &= result[1:, :]
        shifted[:, 1:] &= result[:, :-1]
        shifted[:, :-1] &= result[:, 1:]
        shifted[0, :] = False
        shifted[-1, :] = False
        shifted[:, 0] = False
        shifted[:, -1] = False
        result = shifted
    return result


def resized_premultiplied(rgb: np.ndarray, alpha: np.ndarray, size: int) -> Image.Image:
    """Downsample colour and coverage together in premultiplied alpha, then
    divide it back out. Straight-alpha resizing is what leaves dark fringes,
    because the transparent pixels are black."""
    rgb_image = Image.fromarray(rgb.astype(np.uint8), mode="RGB")
    alpha_image = Image.fromarray(alpha.astype(np.uint8), mode="L")

    coverage = alpha.astype(np.float32) / 255.0
    premultiplied = rgb.astype(np.float32) * coverage[:, :, None]

    channels = []
    for index in range(3):
        plane = Image.fromarray(premultiplied[:, :, index], mode="F")
        channels.append(np.array(plane.resize((size, size), Image.LANCZOS)))

    scaled_alpha = np.array(alpha_image.resize((size, size), Image.LANCZOS))
    scaled_coverage = scaled_alpha.astype(np.float32) / 255.0

    colour = np.stack(channels, axis=2)
    with np.errstate(divide="ignore", invalid="ignore"):
        colour = np.where(
            scaled_coverage[:, :, None] > 0.002,
            colour / scaled_coverage[:, :, None],
            colour,
        )
    colour = np.clip(colour, 0, 255).astype(np.uint8)

    out = np.dstack([colour, scaled_alpha.astype(np.uint8)])
    return Image.fromarray(out, mode="RGBA")


def main() -> int:
    source = Image.open(SOURCE).convert("RGB")
    rgb = np.array(source)
    print("source:", source.size)

    outside = outside_mask(rgb)
    print("outside pixels: %.1f%%" % (100.0 * outside.mean()))

    inside = erode(~outside, 1)
    alpha = np.where(inside, 255, 0).astype(np.uint8)

    # A hard 0/255 edge at full resolution becomes a clean curve once it is
    # downsampled with Lanczos; the sizes are all well below the original.
    import os

    os.makedirs(OUT, exist_ok=True)

    frames = {}
    for size in SIZES:
        image = resized_premultiplied(rgb, alpha, size)
        image.save(f"{OUT}/mero-packer-{size}.png")
        frames[size] = image

    largest = resized_premultiplied(rgb, alpha, 256)
    largest.save(
        "/workspace/icon-build/MeroPacker.ico",
        format="ICO",
        sizes=[(s, s) for s in SIZES],
        append_images=[frames[s] for s in SIZES if s != 256],
    )

    # Renders for looking at, on both a light and a dark background.
    for size in (256, 48, 16):
        frame = frames[size]
        for name, background in (("light", (243, 243, 243, 255)), ("dark", (32, 32, 32, 255))):
            canvas = Image.new("RGBA", (size + 16, size + 16), background)
            canvas.alpha_composite(frame, (8, 8))
            canvas.resize((canvas.width * 4, canvas.height * 4), Image.NEAREST).save(
                f"{OUT}/preview-{size}-{name}.png"
            )

    print("wrote", OUT)
    return 0


if __name__ == "__main__":
    sys.exit(main())
