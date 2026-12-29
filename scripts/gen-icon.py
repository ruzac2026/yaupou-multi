#!/usr/bin/env python3
"""Generate the 1024x1024 app icon source PNG (pure stdlib, no Pillow).

Orange rounded square with a white stylised 「有」 glyph drawn from thick
strokes. CI feeds the result to `tauri icon`, which derives every size,
the .icns and the .ico from it, so no icon binaries need to live in git.

Usage: python3 scripts/gen-icon.py [output.png]   (default: app-icon.png)
"""

import struct
import sys
import zlib
from pathlib import Path

SIZE = 1024
INSET = 56          # transparent margin around the rounded square
RADIUS = 200        # corner radius of the square
TOP = (255, 138, 42)     # orange, top of gradient
BOTTOM = (242, 84, 10)   # orange, bottom of gradient
WHITE = (255, 255, 255, 255)
STROKE_R = 30       # half-thickness of the glyph strokes

# Stylised 「有」 as line segments in 1024x1024 coordinates.
STROKES = [
    ((300, 290), (724, 290)),   # top horizontal
    ((512, 210), (380, 470)),   # falling diagonal
    ((380, 470), (660, 470)),   # top of 月
    ((380, 470), (380, 780)),   # left vertical
    ((660, 470), (660, 780)),   # right vertical
    ((380, 625), (660, 625)),   # middle horizontal
    ((380, 780), (660, 780)),   # bottom horizontal
]


def rounded_row_span(y):
    """Return (x0, x1) inclusive span of the rounded square on row y."""
    lo, hi = INSET, SIZE - 1 - INSET
    if y < lo or y > hi:
        return None
    if lo + RADIUS <= y <= hi - RADIUS:
        return lo, hi
    cy = lo + RADIUS if y < lo + RADIUS else hi - RADIUS
    dy = y - cy
    dx = int((RADIUS * RADIUS - dy * dy) ** 0.5)
    return lo + RADIUS - dx, hi - RADIUS + dx


def stamp_disc(px, cx, cy, r, color):
    """Fill a filled circle of radius r centred at (cx, cy)."""
    r2 = r * r
    for y in range(max(0, cy - r), min(SIZE, cy + r + 1)):
        dy = y - cy
        dx = int((r2 - dy * dy) ** 0.5)
        row = y * SIZE * 4
        for x in range(max(0, cx - dx), min(SIZE, cx + dx + 1)):
            i = row + x * 4
            px[i:i + 4] = color


def draw_stroke(px, p0, p1):
    """Draw a thick round-capped line by stamping discs along it."""
    steps = max(abs(p1[0] - p0[0]), abs(p1[1] - p0[1])) // 4 + 1
    for s in range(steps + 1):
        x = round(p0[0] + (p1[0] - p0[0]) * s / steps)
        y = round(p0[1] + (p1[1] - p0[1]) * s / steps)
        stamp_disc(px, x, y, STROKE_R, bytes(WHITE))


def render():
    px = bytearray(SIZE * SIZE * 4)  # transparent RGBA
    lo, hi = INSET, SIZE - 1 - INSET
    for y in range(SIZE):
        span = rounded_row_span(y)
        if span is None:
            continue
        t = (y - lo) / (hi - lo)
        color = bytes((
            round(TOP[0] + (BOTTOM[0] - TOP[0]) * t),
            round(TOP[1] + (BOTTOM[1] - TOP[1]) * t),
            round(TOP[2] + (BOTTOM[2] - TOP[2]) * t),
            255,
        ))
        row = y * SIZE * 4
        for x in range(span[0], span[1] + 1):
            i = row + x * 4
            px[i:i + 4] = color
    for p0, p1 in STROKES:
        draw_stroke(px, p0, p1)
    return px


def chunk(tag, data):
    return (struct.pack(">I", len(data)) + tag + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF))


def write_png(path, px):
    raw = bytearray()
    stride = SIZE * 4
    for y in range(SIZE):
        raw.append(0)  # filter: none
        raw += px[y * stride:(y + 1) * stride]
    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(bytes(raw), 9))
    png += chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def main(argv):
    out = Path(argv[1]) if len(argv) > 1 else Path("app-icon.png")
    write_png(out, render())
    print(f"wrote {out} ({SIZE}x{SIZE})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
