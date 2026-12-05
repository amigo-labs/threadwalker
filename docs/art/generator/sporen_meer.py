"""Sporenwolke (Welt 7) und das Wasser des Meers (Welt 5).

`sporenwolke/tiles`: 0–3 Moosboden, 4 Dickicht, 5 Dunkel, 6 Dunkel beleuchtet (Glutkappe),
7 Geröll. `sporenwolke/pilz_0..2` (32 x 48): drei Pilzformen fürs Dickicht – Kuppel, Spitzhut,
Büschel. `meer/tiles`: 0–3 Wasser neu; 4–9 (Planken, Geisterplanken, Dach) werden aus der
vorhandenen Datei unverändert übernommen.
Aufruf: `python3 sporen_meer.py` (schreibt nach assets/sprites, Vorschau nach docs/art).
"""
import math
import os
import numpy as np
from pixel import (canvas, draw, tone, value_noise, noise_fast, ramp, shade, rim_light, outline, glow, rng,
                   save_all, sheet, read_frames, HERE)

T = 32
MOSS = [(18, 34, 26, 255), (22, 42, 30, 255), (26, 50, 34, 255), (32, 58, 38, 255), (40, 68, 42, 255)]


def moss(seed, roots):
    a = canvas(T, T)
    n = value_noise(T, T, 8, seed) * 0.7 + value_noise(T, T, 4, seed + 1) * 0.3
    ramp(a, np.ones((T, T), bool), MOSS, n)
    d = draw(a)
    r = rng(seed + 2)
    if roots:
        y = int(r.integers(8, 24))
        pts = [(x, y + int(round(2 * math.sin(x / 4 + seed)))) for x in range(0, 32, 4)]
        d.line(pts, fill=(54, 44, 34, 255), width=2)
        d.line(pts, fill=(78, 64, 46, 255))
    for _ in range(4):
        x, y = int(r.integers(1, 30)), int(r.integers(1, 30))
        d.line([(x, y), (x + 1, y - 1)], fill=(110, 90, 50, 255))
    for _ in range(5):
        x, y = int(r.integers(0, 32)), int(r.integers(0, 32))
        d.point([(x, y)], fill=[(120, 230, 210, 255), (230, 140, 200, 255), (200, 230, 120, 255)][_ % 3])
    return d.done()


def thicket():
    a = canvas(T, T)
    n = value_noise(T, T, 6, 701)
    ramp(a, np.ones((T, T), bool), [(8, 16, 12, 255), (12, 22, 16, 255), (16, 28, 20, 255), (20, 34, 24, 255)],
         n)
    d = draw(a)
    r = rng(702)
    for _ in range(6):
        x0, y0 = int(r.integers(0, 32)), int(r.integers(0, 32))
        x1, y1 = x0 + int(r.integers(-10, 10)), y0 + int(r.integers(-10, 10))
        d.line([(x0, y0), (x1, y1)], fill=(38, 34, 26, 255), width=2)
        d.line([(x0, y0), (x1, y1)], fill=(56, 50, 36, 255))
    for _ in range(3):
        x, y = int(r.integers(2, 30)), int(r.integers(2, 30))
        d.point([(x, y)], fill=(90, 200, 170, 255))
    return d.done()


def dark():
    a = canvas(T, T)
    n = value_noise(T, T, 8, 711)
    ramp(a, np.ones((T, T), bool), [(0, 0, 0, 255), (3, 4, 4, 255), (6, 8, 7, 255), (9, 12, 10, 255)], n)
    return a


def dark_lit():
    a = moss(721, False)
    yy, xx = np.mgrid[0:T, 0:T]
    w = np.clip(1 - np.hypot(xx - 15.5, yy - 15.5) / 26, 0, 1)[:, :, None]
    warm = np.array([255, 160, 80], float)
    a[:, :, :3] = np.clip(a[:, :, :3] * (1 + 0.5 * w) + warm * 0.28 * w, 0, 255).astype(np.uint8)
    return a


def rubble():
    a = moss(731, False)
    r = rng(732)
    for box in ([3, 5, 15, 15], [14, 2, 28, 13], [6, 15, 19, 28], [18, 14, 29, 27]):
        st = canvas(T, T)
        d = draw(st)
        v = 120 + int(r.integers(-14, 14))
        d.ellipse(box, fill=(v, v - 4, v - 10, 255))
        st = shade(d.done(), strength=0.6)
        st = rim_light(st, (186, 182, 170, 255))
        st = outline(st, (20, 22, 18, 255))
        m = st[:, :, 3] > 0
        a[m] = st[m]
    d = draw(a)
    d.point([(9, 9), (21, 7), (12, 21)], fill=(70, 120, 60, 255))
    return d.done()


def mushroom(kind):
    W, H = 32, 48
    a = canvas(W, H)
    d = draw(a)
    stem = (214, 204, 180, 255)
    if kind == 0:   # Kuppel, violett, mit Punkten
        d.polygon([(12, 47), (20, 47), (19, 20), (13, 20)], fill=stem)
        d.pieslice([2, 2, 29, 34], 180, 360, fill=(140, 70, 180, 255))
        d.rectangle([3, 17, 28, 19], fill=(96, 44, 128, 255))
        cap_c = (140, 70, 180, 255)
    elif kind == 1:  # Spitzhut, türkis, hoch und schmal
        d.polygon([(13, 47), (19, 47), (18, 24), (14, 24)], fill=stem)
        d.polygon([(16, 1), (27, 24), (5, 24)], fill=(50, 150, 160, 255))
        cap_c = (50, 150, 160, 255)
    else:            # Büschel: drei kleine rosa Hüte auf gebogenen Stielen
        for sx, top, w in ((8, 18, 12), (16, 8, 14), (24, 22, 10)):
            d.line([(16, 47), (sx, top + 4)], fill=stem, width=3)
        for sx, top, w in ((8, 18, 12), (16, 8, 14), (24, 22, 10)):
            d.pieslice([sx - w // 2, top, sx + w // 2, top + w], 180, 360, fill=(200, 100, 140, 255))
        cap_c = (200, 100, 140, 255)
    a = d.done()
    a = shade(a, strength=0.55)
    a = rim_light(a, tone(cap_c, 1.35))
    d = draw(a)
    r = rng(740 + kind)
    if kind == 0:
        for _ in range(6):
            x, y = int(r.integers(6, 26)), int(r.integers(5, 15))
            d.ellipse([x, y, x + 2, y + 1], fill=(236, 210, 250, 255))
    elif kind == 1:
        for y in (10, 16, 21):
            d.line([(16 - y // 3, y), (16 + y // 3, y)], fill=(30, 100, 110, 255))
        d.point([(15, 6), (14, 12)], fill=(190, 255, 250, 255))
        d.line([(6, 24), (26, 24)], fill=(24, 70, 80, 255))
        d.line([(15, 26), (15, 44)], fill=(170, 158, 134, 255))
        d.point([(17, 30), (17, 38)], fill=(236, 228, 208, 255))
    else:
        d.point([(14, 11), (6, 20), (23, 24)], fill=(255, 210, 230, 255))
        for sx, top, w in ((8, 18, 12), (16, 8, 14), (24, 22, 10)):
            d.line([(sx - w // 2 + 1, top + w // 2), (sx + w // 2 - 1, top + w // 2)], fill=(120, 50, 80, 255))
        d.line([(15, 46), (15, 34)], fill=(170, 158, 134, 255))
        d.point([(17, 44), (12, 40)], fill=(240, 232, 214, 255))
    # Sporen, die vom Hut aufsteigen.
    for _ in range(3):
        x, y = int(r.integers(4, 28)), int(r.integers(1, 8))
        if a[y, x, 3] == 0:
            d.point([(x, y)], fill=tone(cap_c, 1.5))
    a = outline(d.done())
    return a


def water(seed):
    a = canvas(T, T)
    n = value_noise(T, T, 8, seed) * 0.6 + value_noise(T, T, 4, seed + 1) * 0.4
    ramp(a, np.ones((T, T), bool), [(14, 26, 52, 255), (18, 32, 62, 255), (22, 38, 72, 255), (26, 46, 82, 255),
                                     (32, 54, 92, 255)], n)
    d = draw(a)
    r = rng(seed + 2)
    # Wellenkämme: kurze, leicht gebogene helle Striche, darunter ein dunkler Schatten.
    for _ in range(4):
        x, y = int(r.integers(-4, 28)), int(r.integers(2, 30))
        w = int(r.integers(5, 9))
        d.line([(x, y + 1), (x + w // 2, y), (x + w, y + 1)], fill=(54, 84, 128, 255))
        d.line([(x + 1, y + 2), (x + w - 1, y + 2)], fill=(12, 22, 44, 255))
    for _ in range(2):
        x, y = int(r.integers(2, 30)), int(r.integers(2, 30))
        d.point([(x, y)], fill=(140, 180, 220, 255))
    return d.done()


def build():
    spore = [moss(751, False), moss(752, True), moss(753, False), moss(754, True), thicket(), dark(),
             dark_lit(), rubble()]
    meer_old = read_frames("meer/tiles")
    meer = [water(761), water(762), water(763), water(764)] + meer_old[4:]
    return [("sporenwolke/tiles", spore), ("sporenwolke/pilz_0", [mushroom(0)]),
            ("sporenwolke/pilz_1", [mushroom(1)]), ("sporenwolke/pilz_2", [mushroom(2)]),
            ("meer/tiles", meer)]


if __name__ == "__main__":
    groups = build()
    sheet(os.path.join(HERE, "../sporen_meer_vorschau.png"),
          [groups[0][1], [g[1][0] for g in groups[1:4]], groups[4][1]], 4)
    if os.environ.get("NUR_VORSCHAU") != "1":
        save_all(groups)
