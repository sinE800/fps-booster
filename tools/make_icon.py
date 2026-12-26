#!/usr/bin/env python3
"""Generate the FPS Booster icon procedurally (no third-party libraries).

Outputs:
  assets/icon_256.png  - preview / README image
  assets/icon_64.rgba  - raw RGBA for the egui window icon and header logo
  assets/app.ico       - multi-size Windows icon (16, 32, 48 as BMP; 256 as PNG)
"""
import math
import os
import struct
import zlib

ROOT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "assets")


def lerp(a, b, t):
    return a + (b - a) * t


def rounded_rect_inside(u, v, r):
    if u < 0.0 or u > 1.0 or v < 0.0 or v > 1.0:
        return False
    dx = max(r - u, 0.0) + max(u - (1.0 - r), 0.0)
    dy = max(r - v, 0.0) + max(v - (1.0 - r), 0.0)
    return dx * dx + dy * dy <= r * r + 1e-12


def point_in_poly(x, y, pts):
    inside = False
    n = len(pts)
    j = n - 1
    for i in range(n):
        xi, yi = pts[i]
        xj, yj = pts[j]
        if ((yi > y) != (yj > y)) and (x < (xj - xi) * (y - yi) / (yj - yi) + xi):
            inside = not inside
        j = i
    return inside


BOLT = [(0.35, -1.0), (-0.62, 0.12), (-0.06, 0.12), (-0.35, 1.0), (0.62, -0.12), (0.06, -0.12)]
BOLT_SCALE = 0.19
BOLT_CX, BOLT_CY = 0.5, 0.51
BOLT_POLY = [(BOLT_CX + px * BOLT_SCALE, BOLT_CY + py * BOLT_SCALE) for px, py in BOLT]


def sample(u, v):
    if not rounded_rect_inside(u, v, 0.22):
        return (0.0, 0.0, 0.0, 0.0)
    # Navy background with a vertical gradient.
    r = lerp(17.0, 9.0, v)
    g = lerp(29.0, 15.0, v)
    b = lerp(48.0, 26.0, v)

    cx, cy = 0.5, 0.54
    radius = 0.30
    half_w = 0.046
    dx = u - cx
    dy = cy - v
    dist = math.hypot(dx, dy)
    ang = math.degrees(math.atan2(dy, dx)) % 360.0

    def near_arc(a0, a1):
        if dist < radius - half_w or dist > radius + half_w:
            return False
        if a0 <= a1:
            if a0 <= ang <= a1:
                return True
        else:
            if ang >= a0 or ang <= a1:
                return True
        for ea in (a0, a1):
            ex = cx + radius * math.cos(math.radians(ea))
            ey = cy - radius * math.sin(math.radians(ea))
            if math.hypot(u - ex, v - ey) <= half_w:
                return True
        return False

    # Gauge track (240 degrees) and cyan value arc (80 %).
    if near_arc(150.0, 30.0):
        r, g, b = 38.0, 58.0, 88.0
    sweep = 240.0 * 0.80
    if near_arc(150.0, (150.0 + sweep) % 360.0):
        r, g, b = 56.0, 189.0, 248.0
    # Green boost bolt in the centre.
    if point_in_poly(u, v, BOLT_POLY):
        r, g, b = 52.0, 211.0, 153.0
    return (r, g, b, 255.0)


def render(size, ss):
    out = bytearray()
    inv = 1.0 / (size * ss)
    n = float(ss * ss)
    for oy in range(size):
        for ox in range(size):
            sr = sg = sb = sa = 0.0
            for sy in range(ss):
                for sx in range(ss):
                    u = (ox * ss + sx + 0.5) * inv
                    v = (oy * ss + sy + 0.5) * inv
                    r, g, b, a = sample(u, v)
                    af = a / 255.0
                    sr += r * af
                    sg += g * af
                    sb += b * af
                    sa += af
            alpha = sa / n
            if alpha <= 0.0:
                out += bytes((0, 0, 0, 0))
            else:
                out += bytes(
                    (
                        max(0, min(255, int(round(sr / n / alpha)))),
                        max(0, min(255, int(round(sg / n / alpha)))),
                        max(0, min(255, int(round(sb / n / alpha)))),
                        max(0, min(255, int(round(alpha * 255.0)))),
                    )
                )
    return bytes(out)


def encode_png(size, rgba):
    raw = bytearray()
    stride = size * 4
    for y in range(size):
        raw.append(0)
        raw += rgba[y * stride : (y + 1) * stride]

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
        + chunk(b"IEND", b"")
    )


def encode_bmp(size, rgba):
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, size * size * 4, 0, 0, 0, 0)
    pixels = bytearray()
    for y in range(size - 1, -1, -1):
        row = y * size * 4
        for x in range(size):
            i = row + x * 4
            pixels += bytes((rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]))
    mask_row = ((size + 31) // 32) * 4
    return header + bytes(pixels) + bytes(mask_row * size)


def encode_ico(images):
    count = len(images)
    header = struct.pack("<HHH", 0, 1, count)
    entries = bytearray()
    data = bytearray()
    offset = 6 + 16 * count
    for size, blob in images:
        w = 0 if size >= 256 else size
        entries += struct.pack("<BBBBHHII", w, w, 0, 0, 1, 32, len(blob), offset)
        data += blob
        offset += len(blob)
    return bytes(header + entries + data)


def main():
    rgba64 = render(64, 4)
    with open(os.path.join(ROOT, "icon_64.rgba"), "wb") as f:
        f.write(rgba64)

    rgba256 = render(256, 2)
    png256 = encode_png(256, rgba256)
    with open(os.path.join(ROOT, "icon_256.png"), "wb") as f:
        f.write(png256)

    images = []
    for size, ss in ((16, 4), (32, 4), (48, 4)):
        images.append((size, encode_bmp(size, render(size, ss))))
    images.append((256, png256))
    with open(os.path.join(ROOT, "app.ico"), "wb") as f:
        f.write(encode_ico(images))

    print("icon_64.rgba", len(rgba64))
    print("icon_256.png", len(png256))
    print("app.ico", sum(len(b) for _, b in images) + 6 + 16 * len(images))


if __name__ == "__main__":
    main()
