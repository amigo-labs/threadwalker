"""Kachelblätter von Rostgarten (Welt 3), Kabinett (Welt 4) und Meridian (Hub).

`rostgarten/tiles`: 0–3 Boden, 4–5 Pfad.
`kabinett/tiles`: 0–3 Boden, 4 Wand (Schrank), 5 Ausgang zu, 6 Ausgang offen.
`meridian/tiles`: 0–2 Pflaster, 3–4 Stadtmauer (Rand, zwei Varianten), 5 Dach (auch im Inversen Meridian, dort getönt).
Aufruf: `python3 kacheln.py` (schreibt nach assets/sprites, Vorschau nach docs/art).
"""
import os
import numpy as np
from pixel import (canvas, draw, tone, value_noise, ramp, shade, rim_light, outline, rng, save_all,
                   sheet, HERE)

T = 32


def ground(base, seed, tones=(0.72, 0.84, 0.94, 1.04, 1.14)):
    a = canvas(T, T)
    n = value_noise(T, T, 8, seed)
    ramp(a, np.ones((T, T), bool), [tone(base, f) for f in tones], n)
    return a


# --- Rostgarten -----------------------------------------------------------------

SOIL = (120, 84, 56, 255)


def rust_ground(seed, grass):
    a = ground(SOIL, seed)
    r = rng(seed + 1)
    d = draw(a)
    for _ in range(7):
        x, y = int(r.integers(0, 32)), int(r.integers(0, 32))
        d.point([(x, y)], fill=(176, 92, 44, 255))
    for _ in range(4):
        x, y = int(r.integers(0, 32)), int(r.integers(0, 32))
        d.point([(x, y)], fill=(72, 50, 34, 255))
    # Ein Stück Schrott: verrostete Schraube.
    x, y = int(r.integers(4, 26)), int(r.integers(4, 26))
    d.ellipse([x, y, x + 3, y + 3], fill=(150, 120, 100, 255), outline=(70, 50, 40, 255))
    d.point([(x + 1, y + 1)], fill=(210, 190, 170, 255))
    if grass:
        for _ in range(5):
            x, y = int(r.integers(2, 30)), int(r.integers(4, 30))
            d.line([(x, y), (x - 1, y - 3)], fill=(84, 130, 60, 255))
            d.line([(x + 1, y), (x + 2, y - 4)], fill=(118, 166, 74, 255))
            d.point([(x + 2, y - 4)], fill=(170, 210, 110, 255))
    return d.done()


def rust_path(seed):
    a = ground((70, 54, 44, 255), seed, (0.7, 0.82, 0.92, 1.0, 1.08))
    r = rng(seed + 1)
    d = draw(a)
    for _ in range(9):
        x, y = int(r.integers(0, 31)), int(r.integers(0, 31))
        c = (118 + int(r.integers(-10, 10)), 108, 100, 255)
        d.rectangle([x, y, x + 1, y + 1], fill=c)
        d.point([(x, y)], fill=tone(c, 1.3))
    x, y = int(r.integers(6, 22)), int(r.integers(6, 22))
    d.ellipse([x, y, x + 7, y + 4], fill=(140, 70, 36, 255))
    d.line([(x + 2, y + 1), (x + 4, y + 1)], fill=(200, 120, 70, 255))
    return d.done()


# --- Kabinett -------------------------------------------------------------------

WOOD = (128, 92, 96, 255)


def floorboards(seed):
    a = canvas(T, T)
    r = rng(seed)
    n = value_noise(T, T, 4, seed)
    for k, (y0, y1) in enumerate([(0, 7), (8, 15), (16, 23), (24, 31)]):
        m = np.zeros((T, T), bool)
        m[y0:y1, :] = True
        tint = 0.9 + 0.2 * r.random()
        ramp(a, m, [tone(WOOD, 0.78 * tint), tone(WOOD, 0.88 * tint), tone(WOOD, 0.98 * tint),
                    tone(WOOD, 1.06 * tint)], np.clip(n * 0.6 + np.sin(np.arange(T) / 2.5 + k)[None, :] * 0.2 + 0.2, 0, 0.999))
        a[y1, :] = tone(WOOD, 0.5)
        a[y0, :] = tone(WOOD, 1.18 * tint)
        cut = int(r.integers(6, 26))
        a[y0:y1, cut] = tone(WOOD, 0.55)
        a[y0 + 1, cut + 2] = (196, 176, 130, 255)
        a[y1 - 2, cut - 3] = (196, 176, 130, 255)
    return a


def cabinet():
    a = canvas(T, T, (52, 30, 40, 255))
    d = draw(a)
    for y0 in (2, 12, 22):
        d.rectangle([2, y0, 29, y0 + 8], fill=(108, 66, 80, 255))
        d.line([(2, y0), (29, y0)], fill=(150, 104, 116, 255))
        d.line([(2, y0 + 8), (29, y0 + 8)], fill=(66, 38, 50, 255))
        d.rectangle([13, y0 + 3, 18, y0 + 5], fill=(214, 176, 90, 255))
        d.point([(13, y0 + 3)], fill=(255, 236, 170, 255))
        d.point([(18, y0 + 5)], fill=(130, 96, 40, 255))
    d.line([(1, 0), (1, 31)], fill=(130, 84, 98, 255))
    d.line([(30, 0), (30, 31)], fill=(40, 22, 30, 255))
    return d.done()


def door(open_):
    a = floorboards(431)
    d = draw(a)
    d.rectangle([4, 1, 27, 31], fill=(150, 126, 90, 255))
    d.rectangle([6, 3, 25, 31], fill=(40, 24, 30, 255))
    if open_:
        for i in range(9):
            t = i / 8
            c = (int(120 + 110 * t), int(220 + 30 * t), int(150 + 80 * t), 255)
            d.rectangle([7 + i, 4, 24 - i, 31], fill=c)
        d.line([(9, 6), (9, 30)], fill=(250, 255, 240, 255))
    else:
        d.rectangle([7, 4, 24, 31], fill=(92, 62, 72, 255))
        for y in (10, 18, 26):
            d.line([(7, y), (24, y)], fill=(62, 40, 48, 255))
        d.rectangle([19, 15, 21, 18], fill=(214, 176, 90, 255))
        d.rectangle([14, 19, 17, 22], fill=(26, 16, 20, 255))
        d.point([(15, 20)], fill=(200, 190, 170, 255))
    d.line([(4, 1), (27, 1)], fill=(206, 182, 140, 255))
    return d.done()


# --- Meridian -------------------------------------------------------------------

def cobbles(seed):
    a = canvas(T, T, (66, 58, 52, 255))
    r = rng(seed)
    for row, y in enumerate(range(0, 32, 8)):
        x = -5 if row % 2 else 0
        while x < 32:
            w = int(r.integers(9, 13))
            stone = canvas(T, T)
            d = draw(stone)
            v = 126 + int(r.integers(-10, 10))
            base = (v, v - 8, v - 20, 255)
            d.rounded_rectangle([x + 1, y + 1, x + w - 1, y + 7], radius=2, fill=base)
            stone = shade(d.done(), strength=0.28)
            stone = rim_light(stone, tone(base, 1.08))
            m = stone[:, :, 3] > 0
            a[m] = stone[m]
            x += w
    n = value_noise(T, T, 8, seed + 7)
    a[:, :, :3] = np.clip(a[:, :, :3] * (0.94 + 0.12 * n[:, :, None]), 0, 255).astype(np.uint8)
    return a


def border_wall(seed, shift):
    """Stadtmauer am Rand: dunkle Quader, damit die HUD-Schrift darauf lesbar bleibt."""
    a = canvas(T, T, (34, 32, 38, 255))
    r = rng(seed)
    for row, y in enumerate(range(0, 32, 16)):
        x = (-8 if row % 2 else 0) + shift
        x -= 16 if x > 0 else 0
        while x < 32:
            sh = canvas(T, T)
            d = draw(sh)
            v = 72 + int(r.integers(-8, 8))
            base = (v, v - 2, v + 6, 255)
            d.rectangle([x + 1, y + 1, x + 14, y + 14], fill=base)
            sh = shade(d.done(), strength=0.4)
            m = sh[:, :, 3] > 0
            a[m] = sh[m]
            x += 16
    n = value_noise(T, T, 6, seed + 3)
    a[:, :, :3] = np.clip(a[:, :, :3] * (0.9 + 0.2 * n[:, :, None]), 0, 255).astype(np.uint8)
    d = draw(a)
    for _ in range(3):
        x, y = int(r.integers(2, 28)), int(r.integers(2, 28))
        d.point([(x, y), (x + 1, y)], fill=(56, 72, 52, 255))
    return d.done()


def roof():
    a = canvas(T, T, (30, 44, 80, 255))
    r = rng(551)
    for row, y in enumerate(range(0, 32, 6)):
        x = -5 if row % 2 else 0
        while x < 32:
            w = 8
            base = (70 + int(r.integers(-8, 8)), 102 + int(r.integers(-8, 8)), 160, 255)
            sh = canvas(T, T)
            d = draw(sh)
            d.rounded_rectangle([x, y, x + w - 1, y + 6], radius=2, fill=base)
            sh = shade(d.done(), light=(0, -1), strength=0.55)
            m = sh[:, :, 3] > 0
            a[m] = sh[m]
            a[min(31, y + 6), max(0, x):min(32, x + w)] = (22, 32, 60, 255)
            x += w
    return a


def build():
    rost = [rust_ground(401, False), rust_ground(402, True), rust_ground(403, False), rust_ground(404, True),
            rust_path(411), rust_path(412)]
    kab = [floorboards(421), floorboards(422), floorboards(423), floorboards(424), cabinet(), door(False),
           door(True)]
    mer = [cobbles(441), cobbles(442), cobbles(443), border_wall(451, 0), border_wall(452, 8), roof()]
    return [("rostgarten/tiles", rost), ("kabinett/tiles", kab), ("meridian/tiles", mer)]


if __name__ == "__main__":
    groups = build()
    sheet(os.path.join(HERE, "../kacheln_vorschau.png"), [g[1] for g in groups], 5)
    if os.environ.get("NUR_VORSCHAU") != "1":
        save_all(groups)
