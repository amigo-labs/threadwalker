"""Amboss (Welt 6): Schmiedehalle, Amboss, Schlote.

`amboss/hintergrund` (640 x 360): Decke aus genieteten Eisenträgern (Zeilen 0–67, dort steht
das HUD), Hallenwand mit fernen Schloten und Glutfenstern (68–246), Steinboden ab Zeile 247
(Entwurfs-y 200) mit Glutschein unter dem Amboss.
`amboss/amboss` (56 x 46), `amboss/schlot_an`, `amboss/schlot_aus` (20 x 96).
Aufruf: `python3 amboss.py` (schreibt nach assets/sprites, Vorschau nach docs/art).
"""
import os
import numpy as np
from pixel import (canvas, draw, tone, value_noise, noise_fast, ramp, shade, rim_light, outline, glow, rng,
                   save_all, sheet, HERE)

W, H = 640, 360
CEIL, FLOOR = 68, 247
ANVIL_CX = 320


def background():
    a = canvas(W, H)
    yy, xx = np.mgrid[0:H, 0:W]
    n = noise_fast(W, H, 24, 801)
    # Hallenwand: von oben dunkel nach unten warm, mit Dunst.
    wall = (yy >= CEIL) & (yy < FLOOR)
    t = np.clip((yy - CEIL) / (FLOOR - CEIL), 0, 1)
    ramp(a, wall, [(18, 10, 10, 255), (26, 14, 12, 255), (36, 18, 14, 255), (48, 24, 16, 255),
                   (62, 30, 18, 255), (78, 38, 20, 255)], np.clip(t * 0.75 + n * 0.25, 0, 0.999))
    d = draw(a)
    r = rng(802)
    # Ferne Schlote in zwei Tiefen, mit glühenden Fenstern.
    for depth, col in ((0, (30, 14, 12, 255)), (1, (20, 10, 10, 255))):
        x = int(r.integers(-10, 20))
        while x < W:
            w = int(r.integers(14, 30)) + depth * 6
            top = int(r.integers(CEIL + 10, CEIL + 90)) - depth * 20
            d.rectangle([x, top, x + w, FLOOR - 1], fill=col)
            d.rectangle([x - 2, top, x + w + 2, top + 3], fill=tone(col, 1.3))
            for wy in range(top + 14, FLOOR - 30, 34):
                if r.random() < 0.35:
                    d.rectangle([x + w // 2 - 1, wy, x + w // 2, wy + 2],
                                fill=(170, 92, 36, 255) if depth else (120, 62, 30, 255))
            x += w + int(r.integers(20, 60))
    # Funken in der Luft.
    for _ in range(70):
        x, y = int(r.integers(0, W)), int(r.integers(CEIL + 4, FLOOR - 4))
        d.point([(x, y)], fill=[(255, 180, 80, 255), (255, 120, 40, 255), (255, 230, 150, 255)][_ % 3])
    a = d.done()
    # Decke: Eisenträger mit Nieten, darunter ein dunkler Balken.
    ceil = yy < CEIL
    ramp(a, ceil, [(22, 22, 28, 255), (28, 28, 34, 255), (34, 34, 40, 255), (40, 40, 46, 255)],
         value_noise(W, H, 16, 803))
    d = draw(a)
    for y0 in (0, 22, 44):
        d.line([(0, y0 + 18), (W, y0 + 18)], fill=(16, 16, 20, 255), width=2)
        d.line([(0, y0 + 1), (W, y0 + 1)], fill=(56, 56, 62, 255))
    for x in range(0, W, 64):
        d.rectangle([x, 0, x + 3, CEIL - 1], fill=(18, 18, 22, 255))
        d.line([(x + 4, 0), (x + 4, CEIL - 1)], fill=(50, 50, 56, 255))
        for y in range(6, CEIL - 4, 22):
            for dx in (16, 48):
                d.point([(x + dx, y), (x + dx, y + 11)], fill=(92, 92, 100, 255))
                d.point([(x + dx + 1, y + 1), (x + dx + 1, y + 12)], fill=(14, 14, 18, 255))
    d.rectangle([0, CEIL - 4, W, CEIL - 1], fill=(14, 12, 16, 255))
    a = d.done()
    # Boden: Steinplatten, nah größer als fern, mit Ruß und Glutschein unter dem Amboss.
    floor = yy >= FLOOR
    fn = value_noise(W, H, 8, 804) * 0.6 + noise_fast(W, H, 3, 805) * 0.4
    ramp(a, floor, [(40, 36, 36, 255), (50, 45, 44, 255), (60, 54, 52, 255), (70, 63, 60, 255),
                    (80, 72, 68, 255)], fn)
    d = draw(a)
    rows = [FLOOR, FLOOR + 14, FLOOR + 34, FLOOR + 62, FLOOR + 100, H]
    for i, y in enumerate(rows[:-1]):
        d.line([(0, y), (W, y)], fill=(26, 22, 22, 255))
        step = 40 + i * 24
        off = (i % 2) * step // 2
        for x in range(-off, W, step):
            d.line([(x, y), (x, rows[i + 1])], fill=(30, 26, 26, 255))
            d.line([(x + 1, y + 1), (x + step - 2, y + 1)], fill=(92, 84, 78, 255))
    for _ in range(90):
        x, y = int(r.integers(0, W)), int(r.integers(FLOOR + 2, H))
        d.point([(x, y)], fill=(28, 24, 24, 255))
    d.line([(0, FLOOR), (W, FLOOR)], fill=(120, 80, 56, 255))
    a = d.done()
    gw = np.clip(1 - np.hypot((xx - ANVIL_CX) / 170, (yy - FLOOR - 18) / 60), 0, 1) * floor
    a[:, :, :3] = np.clip(a[:, :, :3] + np.array([90, 40, 10]) * gw[:, :, None] ** 1.5, 0, 255).astype(np.uint8)
    return a


def anvil():
    a = canvas(56, 46)
    d = draw(a)
    # Holzklotz.
    d.rectangle([14, 26, 41, 44], fill=(110, 72, 44, 255))
    a = d.done()
    m = a[:, :, 3] > 0
    ramp(a, m, [(70, 44, 28, 255), (92, 60, 36, 255), (114, 76, 46, 255), (134, 92, 56, 255)],
         np.clip(np.sin(np.arange(56) / 2.0)[None, :] * 0.3 + noise_fast(56, 46, 4, 811) * 0.7, 0, 0.999))
    d = draw(a)
    for x in (19, 27, 35):
        d.line([(x, 27), (x, 44)], fill=(64, 40, 26, 255))
    d.rectangle([13, 30, 42, 32], fill=(60, 60, 66, 255))
    d.point([(16, 31), (39, 31)], fill=(150, 150, 160, 255))
    # Eisen: Horn links, Bahn oben, Taille, Fuß.
    iron = (96, 100, 112, 255)
    d.polygon([(2, 6), (14, 4), (14, 10), (6, 9)], fill=iron)
    d.rectangle([14, 2, 50, 10], fill=iron)
    d.polygon([(20, 10), (44, 10), (38, 17), (26, 17)], fill=iron)
    d.rectangle([24, 17, 40, 21], fill=iron)
    d.polygon([(18, 26), (46, 26), (40, 21), (24, 21)], fill=iron)
    a = d.done()
    a = shade(a, strength=0.5)
    d = draw(a)
    d.line([(14, 2), (50, 2)], fill=(196, 202, 214, 255))
    d.line([(4, 6), (14, 4)], fill=(170, 176, 190, 255))
    d.point([(30, 3), (40, 3)], fill=(240, 244, 255, 255))
    d.line([(46, 4), (49, 4)], fill=(255, 150, 60, 255))
    return outline(d.done())


def chimney(on):
    a = canvas(20, 96)
    d = draw(a)
    d.rectangle([3, 12, 16, 94], fill=(110, 56, 44, 255))
    a = d.done()
    m = a[:, :, 3] > 0
    ramp(a, m, [(70, 34, 28, 255), (90, 44, 34, 255), (110, 56, 42, 255), (130, 68, 50, 255)],
         noise_fast(20, 96, 3, 821))
    a = shade(a, strength=0.5)
    d = draw(a)
    for y in range(18, 94, 8):
        d.line([(3, y), (16, y)], fill=(54, 26, 22, 255))
        off = 0 if (y // 8) % 2 else 6
        d.line([(3 + off + 3, y - 7), (3 + off + 3, y - 1)], fill=(60, 30, 24, 255))
    d.rectangle([1, 9, 18, 13], fill=(84, 80, 84, 255))
    d.line([(1, 9), (18, 9)], fill=(140, 136, 140, 255))
    if on:
        d.ellipse([5, 3, 14, 10], fill=(255, 170, 70, 255))
        d.ellipse([7, 5, 12, 9], fill=(255, 240, 180, 255))
    else:
        d.ellipse([5, 6, 14, 10], fill=(60, 40, 34, 255))
        d.point([(9, 8)], fill=(150, 70, 40, 255))
    a = outline(d.done())
    if on:
        a = glow(a, 9.5, 6.5, 8, (255, 160, 60), 120)
    return a


def build():
    return [("amboss/hintergrund", [background()]), ("amboss/amboss", [anvil()]),
            ("amboss/schlot_an", [chimney(True)]), ("amboss/schlot_aus", [chimney(False)])]


if __name__ == "__main__":
    groups = build()
    sheet(os.path.join(HERE, "../amboss_vorschau.png"), [[g[1][0] for g in groups[1:]]], 4)
    sheet(os.path.join(HERE, "../amboss_hintergrund_vorschau.png"), [groups[0][1]], 1)
    if os.environ.get("NUR_VORSCHAU") != "1":
        save_all(groups)
