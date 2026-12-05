"""Sprites der Frequenz (Welt 8): eine Welt aus Schall, Amigo als Lichtpunkt, Boss „Static“.

Das Spielfeld (480 x 270) sitzt im Hintergrund bei (80, 45); der Rahmen bleibt dort.
Aufruf: `python3 frequenz.py` (schreibt nach assets/sprites/frequenz, Vorschau nach docs/art).
"""
import math
import os
import numpy as np
from pixel import (canvas, draw, tone, noise_fast, ramp, shade, outline, glow, rng, save_all, sheet, HERE)

FX, FY, FW, FH = 80, 45, 480, 270


def background():
    W, H = 640, 360
    a = canvas(W, H)
    n = noise_fast(W, H, 40, 401)
    # Rand: dunkle Schallringe um die Mitte des Feldes.
    yy, xx = np.mgrid[0:H, 0:W]
    dist = np.hypot(xx - W / 2, (yy - H / 2) * 1.6)
    rings = (np.sin(dist / 9.0) * 0.5 + 0.5) * 0.35
    v = np.clip(n * 0.45 + rings + 0.05, 0, 0.999)
    edge = [(4, 3, 10, 255), (6, 4, 14, 255), (8, 6, 18, 255), (11, 8, 24, 255), (14, 10, 30, 255),
            (18, 12, 36, 255)]
    ramp(a, np.ones((H, W), bool), edge, v)
    # Feld: Spektrogramm aus waagerechten Frequenzbändern, sehr dunkel.
    field = np.zeros((H, W), bool)
    field[FY:FY + FH, FX:FX + FW] = True
    bands = (np.sin(yy / 5.0 + np.sin(xx / 37.0) * 2.0) * 0.5 + 0.5)
    v2 = np.clip(bands * 0.35 + n * 0.4 + 0.1, 0, 0.999)
    inner = [(10, 7, 26, 255), (12, 8, 30, 255), (14, 10, 34, 255), (17, 12, 39, 255), (20, 14, 44, 255),
             (23, 16, 50, 255)]
    ramp(a, field, inner, v2)
    d = draw(a)
    r = rng(402)
    # Farben entsprechen Frequenzen: feine Punkte in Spektralfarben.
    for _ in range(160):
        x, y = int(r.integers(FX + 2, FX + FW - 2)), int(r.integers(FY + 2, FY + FH - 2))
        hue = (x - FX) / FW
        c = (int(90 + 120 * hue), 70, int(200 - 110 * hue), 255)
        d.point([(x, y)], fill=c)
    # Rahmen.
    d.rectangle([FX - 2, FY - 2, FX + FW + 1, FY + FH + 1], outline=(92, 78, 150, 255))
    d.rectangle([FX - 1, FY - 1, FX + FW, FY + FH], outline=(46, 38, 82, 255))
    for x in range(FX, FX + FW, 24):
        d.point([(x, FY - 2), (x, FY + FH + 1)], fill=(150, 130, 220, 255))
    return d.done()


def light():
    """Amigo als Lichtpunkt: heller Kern, weicher Schein (kein Umriss, es ist Licht)."""
    a = canvas(24, 24)
    d = draw(a)
    d.ellipse([8, 8, 15, 15], fill=(170, 240, 255, 255))
    d.ellipse([10, 10, 13, 13], fill=(255, 255, 255, 255))
    a = d.done()
    return glow(a, 11.5, 11.5, 12, (120, 210, 255), 170)


def dissonance(frame):
    """Dissonanz: zackiges Kratzwesen; die zwei Bilder zucken gegeneinander."""
    a = canvas(24, 24)
    d = draw(a)
    turn = 0.0 if frame == 0 else math.pi / 7
    pts = []
    for k in range(14):
        ang = turn + k * 2 * math.pi / 14
        rad = 10 if k % 2 == 0 else (5 if frame == 0 else 6)
        pts.append((12 + rad * math.cos(ang), 12 + rad * math.sin(ang)))
    d.polygon(pts, fill=(200, 50, 90, 255))
    a = shade(d.done(), strength=0.6)
    d = draw(a)
    d.ellipse([9, 9, 15, 15], fill=(60, 10, 30, 255))
    d.point([(10, 11) if frame == 0 else (11, 10), (14, 11) if frame == 0 else (13, 12)], fill=(255, 230, 120, 255))
    d.line([(4, 6), (8, 9)] if frame == 0 else [(17, 4), (15, 8)], fill=(255, 150, 170, 255))
    return outline(d.done())


def static(frame):
    """Static: ein flackerndes Fraktal aus Rauschen und Glassplittern."""
    W, H = 48, 40
    r = rng(500 + frame)
    a = canvas(W, H)
    d = draw(a)
    # Grundform: ein unregelmäßiger Stern, jede Spitze wieder gezackt.
    pts = []
    for k in range(18):
        ang = k * 2 * math.pi / 18 + frame * 0.6
        rad = (21 if k % 2 == 0 else 14) + r.integers(-2, 2)
        pts.append((24 + rad * math.cos(ang), 20 + rad * 0.86 * math.sin(ang)))
    d.polygon(pts, fill=(120, 120, 130, 255))
    a = d.done()
    m = a[:, :, 3] > 0
    n = noise_fast(W, H, 3, 510 + frame)
    grey = [(40, 40, 50, 255), (78, 78, 90, 255), (120, 120, 132, 255), (170, 170, 180, 255), (220, 220, 228, 255)]
    ramp(a, m, grey, n)
    d = draw(a)
    # Störstreifen in Fehlfarben.
    for _ in range(3):
        y = int(r.integers(6, 34))
        c = [(255, 60, 120), (60, 230, 255), (250, 230, 80)][int(r.integers(0, 3))]
        x0 = int(r.integers(8, 20))
        d.line([(x0, y), (x0 + int(r.integers(8, 20)), y)], fill=c + (255,))
    # Ein Auge im Rauschen.
    d.ellipse([19, 15, 29, 25], fill=(10, 8, 14, 255))
    d.ellipse([22 + frame, 18, 26 + frame, 22], fill=(255, 255, 255, 255))
    a = d.done()
    a[~m] = (0, 0, 0, 0)
    return outline(a)


def shot(w, h, core, edge):
    a = canvas(w, h)
    d = draw(a)
    d.ellipse([0, 0, w - 1, h - 1], fill=edge + (255,))
    d.ellipse([w // 4, h // 6, w - 1 - w // 4, h - 1 - h // 6], fill=core + (255,))
    return d.done()


def build():
    return [("frequenz/hintergrund", [background()]), ("frequenz/licht", [light()]),
            ("frequenz/dissonanz", [dissonance(0), dissonance(1)]),
            ("frequenz/static", [static(0), static(1), static(2)]),
            ("frequenz/schuss_stark", [shot(8, 16, (230, 255, 255), (90, 220, 240))]),
            ("frequenz/schuss_schwach", [shot(4, 10, (210, 190, 255), (120, 100, 200))])]


if __name__ == "__main__":
    groups = build()
    small = [f for name, frames in groups if name != "frequenz/hintergrund" for f in frames]
    sheet(os.path.join(HERE, "../frequenz_vorschau.png"), [small], 6)
    sheet(os.path.join(HERE, "../frequenz_hintergrund_vorschau.png"), [groups[0][1]], 1)
    if os.environ.get("NUR_VORSCHAU") != "1":
        save_all(groups)
