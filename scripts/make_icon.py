#!/usr/bin/env python3
"""Generate the app icon (bell on a rounded amber square) as an .iconset folder.

Usage: make_icon.py <output.iconset>
"""
import math
import os
import struct
import sys
import zlib

SS = 3  # supersampling per axis


def png(path, size, pixel):
    rows = []
    for y in range(size):
        row = bytearray([0])
        for x in range(size):
            row += bytes(pixel(x, y, size))
        rows.append(bytes(row))
    raw = b"".join(rows)

    def chunk(tag, data):
        c = struct.pack(">I", len(data)) + tag + data
        return c + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    data = b"\x89PNG\r\n\x1a\n"
    data += chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0))
    data += chunk(b"IDAT", zlib.compress(raw, 9))
    data += chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(data)


def in_bell(u, v):
    """u, v in 0..1 (icon space). Bell centered, same shape as the tray icon."""
    x, y = u * 44, v * 44
    c = 22.0
    knob = math.hypot(x - c, y - 7.0) <= 2.6
    body = 9.0 <= y <= 31.0 and abs(x - c) <= 5.5 + 10.5 * ((y - 9.0) / 22.0) ** 1.6
    rim = 30.0 <= y <= 34.0 and abs(x - c) <= 17.0
    clapper = math.hypot(x - c, y - 38.0) <= 3.4
    return knob or body or rim or clapper


def in_tile(u, v):
    """Rounded square with margin, macOS style."""
    m, r = 0.06, 0.2
    x, y = min(max(u, m + r), 1 - m - r), min(max(v, m + r), 1 - m - r)
    inside_box = m <= u <= 1 - m and m <= v <= 1 - m
    return inside_box and math.hypot(u - x, v - y) <= r


def pixel(x, y, size):
    acc = [0.0, 0.0, 0.0, 0.0]
    for sy in range(SS):
        for sx in range(SS):
            u = (x + (sx + 0.5) / SS) / size
            v = (y + (sy + 0.5) / SS) / size
            if not in_tile(u, v):
                continue
            # Vertical gradient amber tile, dark bell.
            if in_bell(u * 1.0, v * 1.0):
                col = (0x2A, 0x1C, 0x06)
            else:
                t = v
                col = (
                    int(0xF2 - 30 * t),
                    int(0xB8 - 40 * t),
                    int(0x4A - 20 * t),
                )
            acc[0] += col[0]
            acc[1] += col[1]
            acc[2] += col[2]
            acc[3] += 255
    if acc[3] == 0:
        return (0, 0, 0, 0)
    # Average colour over covered samples; alpha is the coverage fraction.
    return (
        int(acc[0] * 255 / acc[3]),
        int(acc[1] * 255 / acc[3]),
        int(acc[2] * 255 / acc[3]),
        int(acc[3] / (SS * SS)),
    )


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    for base in (16, 32, 128, 256, 512):
        png(os.path.join(out, f"icon_{base}x{base}.png"), base, pixel)
        png(os.path.join(out, f"icon_{base}x{base}@2x.png"), base * 2, pixel)


if __name__ == "__main__":
    main()
