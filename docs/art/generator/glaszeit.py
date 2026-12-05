"""Sprites der Glaszeit (Welt 11): drei Zeiten, Hindernisse, Samen und zwei Kristalle.

Bildreihenfolge von `glaszeit/tiles` wie im Spiel: 0 Vergangenheit, 1 Gegenwart, 2 Zukunft,
3 Mauer, 4 Fluss, 5 Hecke, 6 Tür, 7 Geröll, 8 Kluft, 9 Brücke, 10 Beet.
Aufruf: `python3 glaszeit.py` (schreibt nach assets/sprites/glaszeit, Vorschau nach docs/art).
"""
import os
import numpy as np
from pixel import (canvas, draw, mix, tone, value_noise, ramp, shade, rim_light, outline, glow,
                   rng, Writer, sheet, HERE)

T = 32


def flagstones(base, mortar, seed, light=1.15, dark=0.78):
    """Steinplatten mit Fugen und weicher Färbung."""
    a = canvas(T, T, mortar)
    n = value_noise(T, T, 8, seed)
    r = rng(seed)
    stones = [(1, 1, 15, 12), (17, 1, 30, 9), (17, 11, 30, 21), (1, 14, 13, 30), (15, 23, 30, 30), (15, 14, 15, 21)]
    stones = [(1, 1, 14, 12), (16, 1, 30, 9), (16, 11, 30, 21), (1, 14, 12, 30), (14, 23, 30, 30), (14, 14, 14, 21)]
    for x0, y0, x1, y1 in stones:
        if x1 <= x0:
            continue
        m = np.zeros((T, T), bool)
        m[y0:y1 + 1, x0:x1 + 1] = True
        tint = 0.92 + 0.16 * r.random()
        cols = [tone(base, dark * tint), tone(base, 0.9 * tint), tone(base, tint), tone(base, light * tint)]
        ramp(a, m, cols, n * 0.7 + 0.15 * r.random())
        a[y0, x0:x1 + 1] = tone(base, light * 1.08 * tint)
        a[y0:y1 + 1, x0] = tone(base, light * 1.04 * tint)
        a[y1, x0:x1 + 1] = tone(base, dark * 0.92 * tint)
    return a


def past_floor():
    a = flagstones((196, 156, 98, 255), (120, 88, 52, 255), 11)
    r = rng(12)
    d = draw(a)
    for _ in range(4):
        x, y = int(r.integers(2, 29)), int(r.integers(3, 29))
        d.line([(x, y), (x - 1, y - 2)], fill=(92, 140, 60, 255))
        d.line([(x + 1, y), (x + 2, y - 3)], fill=(120, 168, 74, 255))
    return d.done()


def present_floor():
    return flagstones((132, 148, 170, 255), (70, 80, 98, 255), 21)


def future_floor():
    a = canvas(T, T, (30, 30, 44, 255))
    n = value_noise(T, T, 8, 31)
    m = np.ones((T, T), bool)
    ramp(a, m, [(24, 24, 38, 255), (30, 31, 46, 255), (36, 38, 55, 255), (42, 46, 64, 255)], n)
    d = draw(a)
    # Feine Haarrisse, die über den Kachelrand weiterlaufen (kein auffälliges Muster).
    d.line([(0, 22), (7, 19), (12, 21)], fill=(18, 17, 28, 255))
    d.line([(20, 31), (22, 25), (28, 23), (31, 22)], fill=(18, 17, 28, 255))
    d.line([(15, 0), (16, 5), (13, 9)], fill=(18, 17, 28, 255))
    d.point([(7, 18), (22, 24)], fill=(70, 140, 160, 255))
    d.point([(16, 5)], fill=(150, 220, 230, 255))
    d.point([(27, 9), (4, 6)], fill=(60, 56, 84, 255))
    d.point([(10, 28)], fill=(90, 80, 130, 255))
    return d.done()


def wall():
    a = canvas(T, T, (52, 46, 44, 255))
    n = value_noise(T, T, 8, 41)
    r = rng(42)
    rows = [(0, 9, 0), (10, 20, 8), (21, 31, 3)]
    for y0, y1, off in rows:
        x = -off
        while x < T:
            w = int(r.integers(9, 14))
            m = np.zeros((T, T), bool)
            m[y0 + 1:y1, max(0, x + 1):min(T, x + w)] = True
            base = (128 + int(r.integers(-10, 10)), 112, 98, 255)
            ramp(a, m, [tone(base, 0.7), tone(base, 0.85), tone(base, 1.0), tone(base, 1.1)], n)
            if 0 <= x + 1 < T:
                a[y0 + 1:y1, x + 1] = tone(base, 1.25)
            a[y0 + 1, max(0, x + 1):min(T, x + w)] = tone(base, 1.2)
            x += w
    return a


def river():
    a = canvas(T, T)
    n = value_noise(T, T, 8, 51)
    m = np.ones((T, T), bool)
    ramp(a, m, [(24, 58, 112, 255), (34, 78, 140, 255), (46, 100, 164, 255), (62, 124, 186, 255)], n)
    d = draw(a)
    for y, x in [(6, 3), (13, 14), (20, 5), (27, 18), (9, 22)]:
        d.arc([x, y, x + 9, y + 5], 200, 340, fill=(150, 200, 235, 255))
        d.point([(x + 4, y)], fill=(230, 245, 255, 255))
    return d.done()


def hedge():
    a = canvas(T, T, (34, 62, 30, 255))
    r = rng(61)
    d = draw(a)
    for _ in range(26):
        x, y = int(r.integers(-2, 32)), int(r.integers(-2, 32))
        rad = int(r.integers(3, 6))
        c = [(48, 92, 40), (62, 116, 50), (80, 140, 60), (104, 162, 72)][int(r.integers(0, 4))]
        d.ellipse([x - rad, y - rad, x + rad, y + rad], fill=c + (255,))
        d.point([(x - 1, y - rad + 1)], fill=(150, 200, 100, 255))
    for x, y in [(6, 9), (21, 18), (12, 26)]:
        d.point([(x, y)], fill=(220, 80, 90, 255))
    return d.done()


def door():
    a = wall()
    d = draw(a)
    d.rectangle([6, 3, 25, 31], fill=(40, 28, 20, 255))
    d.rectangle([8, 5, 23, 31], fill=(116, 74, 42, 255))
    for x in (12, 16, 20):
        d.line([(x, 6), (x, 31)], fill=(86, 54, 30, 255))
    d.line([(8, 5), (23, 5)], fill=(160, 112, 66, 255))
    d.line([(8, 12), (23, 12)], fill=(66, 40, 22, 255))
    d.line([(8, 24), (23, 24)], fill=(66, 40, 22, 255))
    d.rectangle([19, 17, 21, 19], fill=(214, 182, 90, 255))
    d.point([(19, 17)], fill=(255, 240, 170, 255))
    return d.done()


def rubble():
    a = future_floor()
    r = rng(71)
    for i in range(6):
        cx, cy = int(r.integers(4, 28)), int(r.integers(6, 28))
        rad = int(r.integers(4, 8))
        rock = canvas(T, T)
        d = draw(rock)
        d.polygon([(cx - rad, cy + 2), (cx - rad + 2, cy - rad + 1), (cx + 1, cy - rad), (cx + rad, cy - 1),
                   (cx + rad - 1, cy + rad - 2), (cx - 1, cy + rad - 1)], fill=(108, 100, 112, 255))
        rock = d.done()
        rock = shade(rock, strength=0.7)
        rock = rim_light(rock, (170, 162, 176, 255))
        rock = outline(rock)
        m = rock[:, :, 3] > 0
        a[m] = rock[m]
    return a


def chasm():
    a = canvas(T, T, (6, 4, 12, 255))
    n = value_noise(T, T, 8, 81)
    m = np.ones((T, T), bool)
    ramp(a, m, [(4, 2, 10, 255), (10, 6, 20, 255), (18, 10, 32, 255), (28, 16, 44, 255)], n * n)
    d = draw(a)
    for x, y in [(5, 8), (22, 5), (13, 19), (27, 26), (8, 28)]:
        d.point([(x, y)], fill=(160, 140, 220, 255))
    d.line([(0, 0), (31, 0)], fill=(70, 60, 80, 255))
    d.line([(0, 1), (31, 1)], fill=(40, 34, 50, 255))
    return d.done()


def bridge():
    a = chasm()
    d = draw(a)
    for y in (4, 12, 20, 28):
        d.rectangle([0, y - 3, 31, y + 2], fill=(98, 66, 38, 255))
        d.line([(0, y - 3), (31, y - 3)], fill=(150, 108, 64, 255))
        d.line([(0, y + 2), (31, y + 2)], fill=(52, 34, 20, 255))
        d.point([(7, y - 1), (22, y)], fill=(66, 42, 24, 255))
    d.line([(2, 0), (6, 31)], fill=(70, 120, 50, 255))
    d.line([(29, 0), (25, 31)], fill=(70, 120, 50, 255))
    for x, y in [(4, 10), (27, 18), (5, 24)]:
        d.ellipse([x - 2, y - 1, x + 2, y + 2], fill=(92, 156, 66, 255))
    return d.done()


def beet():
    a = past_floor()
    d = draw(a)
    d.rectangle([3, 5, 28, 27], fill=(70, 44, 26, 255))
    for y in range(8, 26, 4):
        d.line([(5, y), (26, y)], fill=(104, 68, 40, 255))
        d.line([(5, y + 1), (26, y + 1)], fill=(52, 32, 18, 255))
    d.rectangle([3, 5, 28, 27], outline=(150, 112, 70, 255))
    d.point([(9, 11), (18, 19), (23, 11)], fill=(120, 170, 80, 255))
    return d.done()


def seed():
    a = canvas(32, 32)
    d = draw(a)
    d.ellipse([10, 13, 22, 26], fill=(150, 96, 48, 255))
    d.line([(16, 13), (16, 7)], fill=(86, 150, 60, 255), width=2)
    d.polygon([(16, 8), (22, 4), (24, 8), (18, 10)], fill=(112, 184, 76, 255))
    d.polygon([(16, 9), (11, 6), (10, 9), (15, 11)], fill=(92, 160, 64, 255))
    a = d.done()
    a = shade(a, strength=0.6)
    d = draw(a)
    d.line([(16, 15), (16, 24)], fill=(110, 66, 30, 255))
    d.point([(13, 16), (12, 17)], fill=(236, 200, 150, 255))
    a = outline(d.done())
    return glow(a, 16, 18, 15, (255, 220, 140), 70)


def crystal(inner):
    a = canvas(32, 48)
    d = draw(a)
    d.rectangle([7, 38, 24, 45], fill=(132, 138, 160, 255))
    d.rectangle([5, 43, 26, 46], fill=(104, 108, 130, 255))
    d.polygon([(16, 2), (26, 14), (24, 36), (16, 40), (8, 36), (6, 14)], fill=(150, 196, 230, 255))
    a = d.done()
    a = shade(a, strength=0.55)
    d = draw(a)
    d.line([(16, 2), (16, 40)], fill=(196, 228, 248, 255))
    d.line([(6, 14), (16, 18), (26, 14)], fill=(110, 156, 200, 255))
    d.line([(8, 36), (16, 30), (24, 36)], fill=(110, 156, 200, 255))
    inner(d)
    d.line([(9, 13), (11, 9)], fill=(240, 250, 255, 255))
    d.line([(8, 39), (23, 39)], fill=(180, 186, 206, 255))
    a = outline(d.done())
    return glow(a, 16, 22, 18, (190, 230, 255), 80)


def child(d):
    d.ellipse([13, 17, 19, 23], fill=(232, 190, 150, 255))
    d.polygon([(12, 24), (20, 24), (21, 33), (11, 33)], fill=(200, 70, 70, 255))
    d.point([(15, 20), (17, 20)], fill=(60, 40, 40, 255))
    d.line([(13, 17), (19, 17)], fill=(120, 70, 40, 255))


def sound(d):
    for r_, c in [(9, (240, 210, 110)), (6, (250, 226, 140)), (3, (255, 244, 190))]:
        d.ellipse([16 - r_, 24 - r_, 16 + r_, 24 + r_], outline=c + (255,))
    d.point([(16, 24)], fill=(255, 255, 230, 255))


def build():
    tiles = [past_floor(), present_floor(), future_floor(), wall(), river(), hedge(), door(), rubble(),
             chasm(), bridge(), beet()]
    singles = [("glaszeit/samen", seed()), ("glaszeit/kristall_kind", crystal(child)),
               ("glaszeit/kristall_klang", crystal(sound))]
    return tiles, singles


if __name__ == "__main__":
    tiles, singles = build()
    sheet(os.path.join(HERE, "../glaszeit_vorschau.png"), [tiles, [f for _, f in singles]], 5)
    if os.environ.get("NUR_VORSCHAU") != "1":
        w = Writer()
        w.save("glaszeit/tiles", tiles)
        for name, f in singles:
            w.save(name, [f])
        w.close()
