#!/usr/bin/env python3
"""Generate the placeholder Mero Packer icon set.

This is deliberately dependency-free (stdlib only) so the icon can be rebuilt
on any machine. Amr's own artwork replaces it: drop the finished PNG/ICO in
src-tauri/icons/ and this script stops being used.
"""

import os
import struct
import zlib

ACCENT = (15, 108, 189)  # Windows 11 accent blue, the same value the UI uses
WHITE = (255, 255, 255)
SIZES = [16, 24, 32, 48, 64, 128, 256]


def rounded_rect_alpha(x, y, size, radius):
    """Coverage of a rounded square that fills the canvas."""
    r = radius
    cx = min(max(x, r), size - 1 - r)
    cy = min(max(y, r), size - 1 - r)
    dx = x - cx
    dy = y - cy
    distance = (dx * dx + dy * dy) ** 0.5
    if distance <= r:
        return 1.0
    return max(0.0, min(1.0, r + 0.5 - distance))


def in_glyph(x, y, size):
    """The tray-and-arrow mark, in fractions of the canvas."""
    fx = x / size
    fy = y / size

    # tray floor
    if 0.20 <= fx <= 0.80 and 0.62 <= fy <= 0.72:
        return True
    # tray walls
    if 0.20 <= fx <= 0.29 and 0.50 <= fy <= 0.72:
        return True
    if 0.71 <= fx <= 0.80 and 0.50 <= fy <= 0.72:
        return True
    # arrow stem
    if 0.44 <= fx <= 0.56 and 0.24 <= fy <= 0.48:
        return True
    # arrow head
    if 0.48 <= fy <= 0.60:
        span = 0.17 * (1.0 - (fy - 0.48) / 0.12)
        if 0.50 - span <= fx <= 0.50 + span:
            return True
    return False


def render(size):
    radius = size * 0.22
    pixels = bytearray()
    for y in range(size):
        for x in range(size):
            alpha = rounded_rect_alpha(x, y, size, radius)
            if alpha <= 0:
                pixels += bytes((0, 0, 0, 0))
                continue
            colour = WHITE if in_glyph(x, y, size) else ACCENT
            pixels += bytes((colour[0], colour[1], colour[2], int(alpha * 255)))
    return bytes(pixels)


def png(size, rgba):
    raw = b"".join(
        b"\x00" + rgba[y * size * 4 : (y + 1) * size * 4] for y in range(size)
    )

    def chunk(tag, data):
        body = tag + data
        return (
            struct.pack(">I", len(data))
            + body
            + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)
        )

    header = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def bmp_entry(size, rgba):
    """A 32-bit BGRA DIB for the ICO, bottom-up, with an AND mask."""
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, 0, 0, 0, 0, 0)
    pixels = bytearray()
    for y in range(size - 1, -1, -1):
        row = rgba[y * size * 4 : (y + 1) * size * 4]
        for x in range(size):
            r, g, b, a = row[x * 4 : x * 4 + 4]
            pixels += bytes((b, g, r, a))
    mask_row = ((size + 31) // 32) * 4
    mask = b"\x00" * (mask_row * size)
    return header + bytes(pixels) + mask


def write_ico(path, images):
    count = len(images)
    header = struct.pack("<HHH", 0, 1, count)
    offset = 6 + 16 * count
    entries = b""
    blobs = b""
    for size, data in images:
        entries += struct.pack(
            "<BBBBHHII",
            0 if size >= 256 else size,
            0 if size >= 256 else size,
            0,
            0,
            1,
            32,
            len(data),
            offset,
        )
        offset += len(data)
        blobs += data
    with open(path, "wb") as handle:
        handle.write(header + entries + blobs)


def main():
    out = os.path.join(os.path.dirname(__file__), "..", "src-tauri", "icons")
    out = os.path.normpath(out)
    os.makedirs(out, exist_ok=True)

    rendered = {}
    for size in SIZES:
        rendered[size] = render(size)

    for size, name in [
        (16, "16x16.png"),
        (32, "32x32.png"),
        (48, "48x48.png"),
        (128, "128x128.png"),
        (256, "128x128@2x.png"),
        (256, "icon.png"),
    ]:
        with open(os.path.join(out, name), "wb") as handle:
            handle.write(png(size, rendered[size]))

    write_ico(
        os.path.join(out, "icon.ico"),
        [(size, bmp_entry(size, rendered[size])) for size in SIZES],
    )
    print(f"icons written to {out}")


if __name__ == "__main__":
    main()
