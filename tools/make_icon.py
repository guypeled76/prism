#!/usr/bin/env python3
"""Draws the icon, a prism splitting light, into crates/app/icon.png."""
import pathlib, struct, zlib

SIZE = 512

def inside(x, y, a, b, c):
    def side(p, q):
        return (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0])
    signs = [side(a, b), side(b, c), side(c, a)]
    return all(s >= 0 for s in signs) or all(s <= 0 for s in signs)

def colour(x, y):
    if inside(x, y, (256, 96), (420, 392), (92, 392)):
        return (108, 192, 216)
    for i, band in enumerate([(69, 209, 143), (240, 190, 90), (185, 160, 230)]):
        top = 210 + i * 46
        if inside(x, y, (300, 250), (512, top), (512, top + 34)):
            return band
    return (13, 16, 19)

rows = b"".join(b"\0" + bytes(v for x in range(SIZE) for v in colour(x, y)) for y in range(SIZE))

def chunk(kind, data):
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", SIZE, SIZE, 8, 2, 0, 0, 0))
png += chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b"")
(pathlib.Path(__file__).parent.parent / "crates/app/icon.png").write_bytes(png)
