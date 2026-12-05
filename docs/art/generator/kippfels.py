"""Sprites des Kippfels (Welt 2): schwebende Steininseln über einem bodenlosen Abgrund.

`kippfels/tiles`: 0–2 Fels (drei Varianten), 3 Dornen (im unteren Teil der Kachel).
Aufruf: `python3 kippfels.py` (schreibt nach assets/sprites/kippfels, Vorschau nach docs/art).
"""
import os
import numpy as np
from pixel import (canvas, draw, tone, value_noise, noise_fast, ramp, shade, rim_light, outline,
                   glow, rng, save_all, sheet, HERE)

T = 32
STONE = (96, 92, 118, 255)
GRAVITIT = (110, 220, 230)


def rock(seed):
    """Fels mit Schichten, Rissen und Gravitit-Splittern; ohne Oben/Unten (Schwerkraft kippt)."""
    a = canvas(T, T)
    n = value_noise(T, T, 8, seed)
    strata = (np.sin(np.arange(T) / 3.2 + seed)[:, None] * 0.18)
    v = np.clip(n * 0.8 + strata + 0.1, 0, 0.999)
    ramp(a, np.ones((T, T), bool),
         [tone(STONE, 0.62), tone(STONE, 0.74), tone(STONE, 0.86), tone(STONE, 0.98), tone(STONE, 1.1)], v)
    r = rng(seed + 1)
    d = draw(a)
    for _ in range(2):
        x, y = int(r.integers(3, 27)), int(r.integers(3, 27))
        d.line([(x, y), (x + int(r.integers(-5, 6)), y + int(r.integers(3, 7)))], fill=tone(STONE, 0.45))
    for _ in range(2):
        x, y = int(r.integers(2, 30)), int(r.integers(2, 30))
        d.point([(x, y)], fill=GRAVITIT + (255,))
        d.point([(x + 1, y)], fill=tone(GRAVITIT + (255,), 0.6))
    a = d.done()
    a[0, :] = tone(STONE, 0.55)
    a[-1, :] = tone(STONE, 0.5)
    a[:, 0] = tone(STONE, 0.55)
    a[:, -1] = tone(STONE, 0.5)
    return a


def spikes():
    """Dornen aus rötlichem Kristall, unten verankert, 24 Pixel hoch."""
    a = canvas(T, T)
    d = draw(a)
    d.rectangle([1, 28, 30, 31], fill=tone(STONE, 0.7))
    for i, x in enumerate((3, 10, 17, 24)):
        h = 22 if i % 2 == 0 else 18
        d.polygon([(x, 29), (x + 3, 29 - h), (x + 6, 29)], fill=(186, 60, 70, 255))
        d.line([(x + 3, 29 - h), (x + 2, 28)], fill=(240, 140, 140, 255))
    a = d.done()
    a = shade(a, strength=0.5)
    return outline(a)


def background():
    """Abgrund: Verlauf ins Schwarze, ferne und nahe Inselsilhouetten, Staub und Gravitit-Funken."""
    W, H = 640, 360
    a = canvas(W, H)
    y = np.arange(H)[:, None] / H
    n = noise_fast(W, H, 48, 201)
    v = np.clip(0.75 - y * 0.8 + (n - 0.5) * 0.25, 0, 0.999)
    sky = [(6, 5, 12, 255), (9, 8, 18, 255), (12, 10, 24, 255), (16, 13, 31, 255), (20, 16, 38, 255),
           (25, 20, 46, 255), (30, 24, 54, 255), (36, 28, 62, 255)]
    ramp(a, np.ones((H, W), bool), sky, v)
    r = rng(202)

    def islands(count, ymin, ymax, size, colour, seed):
        rr = rng(seed)
        out = canvas(W, H)
        for _ in range(count):
            cx = int(rr.integers(0, W))
            cy = int(rr.integers(ymin, ymax))
            s = int(rr.integers(size // 2, size))
            isle = canvas(W, H)
            d = draw(isle)
            # Oberseite: flache Kuppe; Unterseite: zerklüfteter Zapfen.
            top = [(cx - s, cy)]
            for k in range(1, 8):
                t = k / 8
                top.append((cx - s + 2 * s * t, cy - int(s * 0.18 * np.sin(t * np.pi)) - int(rr.integers(0, 2))))
            top.append((cx + s, cy))
            bottom = []
            for k in range(1, 10):
                t = k / 10
                depth = s * (0.25 + 0.95 * np.sin(t * np.pi) ** 1.5) * (0.7 + 0.5 * rr.random())
                bottom.append((cx + s - 2 * s * t, cy + int(depth)))
            d.polygon(top + bottom, fill=colour)
            isle = d.done()
            m = isle[:, :, 3] > 0
            ys = np.nonzero(m)[0]
            if len(ys) == 0:
                continue
            y0, y1 = ys.min(), ys.max()
            g = (np.arange(H)[:, None] - y0) / max(1, y1 - y0)
            for c in range(3):
                ch = isle[:, :, c].astype(float)
                ch = np.where(m, np.clip(ch * (1.25 - 0.6 * g), 0, 255), ch)
                isle[:, :, c] = ch.astype(np.uint8)
            isle = rim_light(isle, tone(colour, 1.9))
            mm = isle[:, :, 3] > 0
            out[mm] = isle[mm]
        return out

    for layer in (islands(9, 40, 300, 30, (20, 17, 34, 255), 210), islands(6, 60, 320, 46, (27, 22, 44, 255), 211)):
        m = layer[:, :, 3] > 0
        a[m] = layer[m]
    d = draw(a)
    for _ in range(140):
        x, yy = int(r.integers(0, W)), int(r.integers(0, H))
        d.point([(x, yy)], fill=(70, 66, 100, 255))
    for _ in range(40):
        x, yy = int(r.integers(0, W)), int(r.integers(0, H))
        d.point([(x, yy)], fill=(90, 190, 200, 255))
    for _ in range(12):
        x, yy = int(r.integers(0, W)), int(r.integers(0, H))
        d.point([(x, yy)], fill=(190, 250, 255, 255))
    return d.done()


def waypoint():
    """Wegpunkt: Steinmännchen mit Faden-Wimpel."""
    a = canvas(32, 32)
    d = draw(a)
    d.ellipse([8, 24, 24, 30], fill=tone(STONE, 0.9))
    d.ellipse([10, 17, 22, 25], fill=tone(STONE, 1.0))
    d.ellipse([12, 11, 20, 18], fill=tone(STONE, 1.1))
    d.line([(16, 11), (16, 2)], fill=(150, 120, 80, 255), width=1)
    d.polygon([(17, 2), (26, 5), (17, 8)], fill=(90, 200, 220, 255))
    a = shade(d.done(), strength=0.6)
    d = draw(a)
    d.point([(14, 13), (12, 19)], fill=tone(STONE, 1.5))
    d.line([(18, 4), (23, 5)], fill=(200, 250, 255, 255))
    return outline(d.done())


def crystal():
    """Gravitit-Kristall: schwebt, violett-türkis, mit Schein."""
    a = canvas(32, 32)
    d = draw(a)
    d.polygon([(16, 3), (23, 12), (20, 26), (12, 26), (9, 12)], fill=(120, 150, 230, 255))
    d.polygon([(23, 12), (27, 17), (22, 24), (20, 20)], fill=(90, 110, 200, 255))
    a = shade(d.done(), strength=0.5)
    d = draw(a)
    d.line([(16, 3), (16, 26)], fill=(170, 240, 250, 255))
    d.line([(9, 12), (16, 15), (23, 12)], fill=(80, 100, 190, 255))
    d.point([(13, 8), (12, 10)], fill=(240, 255, 255, 255))
    a = outline(d.done())
    return glow(a, 16, 16, 16, GRAVITIT, 90)


def anchor(near):
    """Faden-Anker: Metallring auf einem Steinknopf; in Reichweite golden und leuchtend."""
    ring = (236, 196, 96, 255) if near else (130, 110, 80, 255)
    a = canvas(16, 16)
    d = draw(a)
    d.ellipse([2, 2, 13, 13], fill=ring)
    d.ellipse([5, 5, 10, 10], fill=(0, 0, 0, 0))
    d.rectangle([6, 11, 9, 14], fill=tone(STONE, 1.2 if near else 0.8))
    a = shade(d.done(), strength=0.5)
    d = draw(a)
    d.point([(4, 4), (5, 3)], fill=(255, 250, 220, 255) if near else (190, 170, 130, 255))
    return outline(d.done())


def build():
    tiles = [rock(301), rock(302), rock(303), spikes()]
    groups = [("kippfels/tiles", tiles), ("kippfels/hintergrund", [background()]),
              ("kippfels/wegpunkt", [waypoint()]), ("kippfels/kristall", [crystal()]),
              ("kippfels/anker", [anchor(False)]), ("kippfels/anker_nah", [anchor(True)])]
    return groups


if __name__ == "__main__":
    groups = build()
    small = [f for name, frames in groups if name != "kippfels/hintergrund" for f in frames]
    sheet(os.path.join(HERE, "../kippfels_vorschau.png"), [small], 5)
    sheet(os.path.join(HERE, "../kippfels_hintergrund_vorschau.png"), [groups[1][1]], 1)
    if os.environ.get("NUR_VORSCHAU") != "1":
        save_all(groups)
