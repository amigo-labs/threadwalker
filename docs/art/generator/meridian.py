"""Meridian (Hub): Brunnen, Portal und drei unterscheidbare Figuren.

`meridian/brunnen` (128 x 96), `meridian/portal` (96 x 96) werden neu erzeugt.
`meridian/orin`, `meridian/haendlerin`, `meridian/waechter` (64 x 64) waren dieselbe Figur in
drei Farben. Die ausgearbeitete Grundfigur bleibt (`basis/meridian_*.rgba`, rohe RGBA-Bytes der Dateien
vor dieser Änderung); jede Rolle bekommt eigene Merkmale: Orin Schal und Buch, die Händlerin Kopftuch und
Kiepe, der Wächter Helm, Abzeichen und Speer. Die Figur steht in x 19–44, der Kopf in y 0–11.
Aufruf: `python3 meridian.py` (schreibt nach assets/sprites, Vorschau nach docs/art).
"""
import math
import os
import numpy as np
from pixel import (canvas, draw, tone, value_noise, noise_fast, ramp, shade, rim_light, outline, glow, rng,
                   save_all, sheet, HERE)

BASIS = os.path.join(HERE, "basis")


def base(name):
    """Grundfigur als rohe RGBA-Bytes (64 x 64 x 4), damit auch der Test sie ohne Bildbibliothek liest."""
    raw = open(os.path.join(BASIS, f"meridian_{name}.rgba"), "rb").read()
    return np.frombuffer(raw, np.uint8).reshape(64, 64, 4).copy()


def over(dst, src):
    m = src[:, :, 3] > 0
    out = dst.copy()
    out[m] = src[m]
    return out


def layer(fn):
    a = canvas(64, 64)
    d = draw(a)
    fn(d)
    a = shade(d.done(), strength=0.45)
    return outline(a)


def orin():
    fig = base("orin")

    def front(d):
        # Langer Strickschal, ein Ende hängt vorn herab.
        d.rectangle([31, 11, 39, 13], fill=(160, 120, 64, 255))
        d.rectangle([37, 13, 39, 26], fill=(160, 120, 64, 255))
        for y in (16, 20, 24):
            d.line([(37, y), (39, y)], fill=(120, 86, 44, 255))
        # Buch unter dem Arm.
        d.rectangle([15, 27, 23, 37], fill=(120, 40, 44, 255))
        d.line([(16, 28), (16, 36)], fill=(230, 220, 190, 255))
        d.line([(19, 30), (22, 30)], fill=(214, 176, 90, 255))
    return over(fig, layer(front))


def haendlerin():
    fig = base("haendlerin")

    def back(d):
        # Kiepe auf dem Rücken, oben Waren.
        d.rounded_rectangle([39, 12, 52, 36], radius=3, fill=(132, 96, 56, 255))
        for y in range(16, 36, 4):
            d.line([(40, y), (51, y)], fill=(96, 66, 38, 255))
        d.ellipse([40, 7, 45, 12], fill=(200, 60, 50, 255))
        d.ellipse([45, 6, 51, 12], fill=(220, 180, 70, 255))
        d.rectangle([48, 4, 50, 8], fill=(90, 150, 80, 255))

    def front(d):
        # Kopftuch mit Knoten und Zipfel.
        d.pieslice([29, -2, 42, 10], 180, 360, fill=(176, 48, 70, 255))
        d.rectangle([29, 3, 42, 5], fill=(176, 48, 70, 255))
        d.polygon([(41, 4), (45, 9), (42, 10)], fill=(150, 36, 58, 255))
        d.point([(32, 1), (36, 2), (39, 1)], fill=(240, 200, 120, 255))
        # Tragriemen und ein Geldbeutel.
        d.line([(37, 13), (33, 27)], fill=(70, 46, 28, 255), width=2)
        d.ellipse([24, 36, 29, 42], fill=(170, 130, 60, 255))
        d.point([(26, 38)], fill=(250, 220, 120, 255))
    return over(over(layer(back), fig), layer(front))


def waechter():
    fig = base("waechter")

    def back(d):
        # Speer rechts neben der Figur.
        d.line([(48, 6), (48, 63)], fill=(110, 76, 46, 255), width=2)
        d.polygon([(48, 0), (51, 6), (45, 6)], fill=(190, 196, 210, 255))
        d.rectangle([46, 6, 50, 7], fill=(150, 150, 160, 255))

    def front(d):
        # Helm mit Krempe und Busch.
        d.pieslice([29, -3, 41, 9], 180, 360, fill=(150, 156, 170, 255))
        d.rectangle([27, 3, 43, 5], fill=(124, 128, 142, 255))
        d.polygon([(36, -1), (44, 0), (43, 3)], fill=(190, 50, 50, 255))
        # Abzeichen und Gürtel mit Schnalle.
        d.polygon([(27, 19), (31, 19), (31, 22), (29, 24), (27, 22)], fill=(220, 190, 90, 255))
        d.line([(23, 33), (39, 33)], fill=(60, 40, 30, 255), width=2)
        d.rectangle([30, 32, 32, 34], fill=(220, 190, 90, 255))
    return over(over(layer(back), fig), layer(front))


def fountain():
    W, H = 128, 96
    a = canvas(W, H)
    d = draw(a)
    d.ellipse([2, 14, 125, 92], fill=(150, 140, 128, 255))
    a = d.done()
    rim = a[:, :, 3] > 0
    ramp(a, rim, [(104, 96, 88, 255), (124, 116, 106, 255), (144, 136, 124, 255), (164, 156, 142, 255),
                  (184, 176, 160, 255)], value_noise(W, H, 6, 901))
    a = shade(a, strength=0.45)
    d = draw(a)
    # Fugen im Steinrand.
    for k in range(16):
        ang = k * 2 * math.pi / 16
        x0, y0 = 63.5 + 61 * math.cos(ang), 53 + 38 * math.sin(ang)
        x1, y1 = 63.5 + 50 * math.cos(ang), 53 + 30 * math.sin(ang)
        d.line([(x0, y0), (x1, y1)], fill=(84, 78, 72, 255))
    # Wasser.
    water = canvas(W, H)
    dw = draw(water)
    dw.ellipse([13, 23, 114, 83], fill=(60, 120, 180, 255))
    water = dw.done()
    wm = water[:, :, 3] > 0
    yy, xx = np.mgrid[0:H, 0:W]
    ripple = (np.sin(np.hypot(xx - 63.5, (yy - 53) * 1.6) / 3.0) * 0.5 + 0.5)
    ramp(water, wm, [(30, 74, 130, 255), (40, 92, 150, 255), (52, 112, 170, 255), (70, 136, 190, 255),
                     (110, 170, 214, 255)], np.clip(ripple * 0.5 + value_noise(W, H, 8, 902) * 0.5, 0, 0.999))
    a = over(a, water)
    d = draw(a)
    d.line([(16, 50), (20, 38), (32, 29)], fill=(170, 210, 240, 255))
    # Mittelsäule mit Wasserstrahl.
    d.ellipse([50, 42, 77, 62], fill=(150, 142, 130, 255))
    d.ellipse([56, 45, 71, 57], fill=(120, 190, 236, 255))
    d.ellipse([60, 48, 67, 54], fill=(220, 244, 255, 255))
    r = rng(903)
    for _ in range(14):
        x, y = int(r.integers(22, 106)), int(r.integers(30, 78))
        if wm[y, x]:
            d.line([(x, y), (x + 3, y)], fill=(150, 200, 236, 255))
    return outline(d.done())


def portal():
    W = H = 96
    a = canvas(W, H)
    d = draw(a)
    d.ellipse([2, 2, 93, 93], fill=(70, 62, 80, 255))
    a = d.done()
    ring = a[:, :, 3] > 0
    ramp(a, ring, [(40, 34, 50, 255), (54, 46, 64, 255), (70, 62, 80, 255), (88, 80, 98, 255)],
         value_noise(W, H, 6, 911))
    a = shade(a, strength=0.5)
    a = rim_light(a, (130, 120, 150, 255))
    d = draw(a)
    for k in range(12):
        ang = k * 2 * math.pi / 12 - math.pi / 2
        x, y = 47.5 + 42 * math.cos(ang), 47.5 + 42 * math.sin(ang)
        d.ellipse([x - 2, y - 2, x + 2, y + 2], fill=(240, 200, 110, 255))
        d.point([(x - 1, y - 1)], fill=(255, 245, 210, 255))
    a = d.done()
    # Wirbel.
    yy, xx = np.mgrid[0:H, 0:W]
    rr = np.hypot(xx - 47.5, yy - 47.5)
    th = np.arctan2(yy - 47.5, xx - 47.5)
    inner = rr < 36
    v = (np.sin(th * 2 + rr / 3.2) * 0.5 + 0.5) * 0.7 + (1 - rr / 36) * 0.3
    ramp(a, inner, [(30, 10, 60, 255), (56, 20, 100, 255), (90, 40, 150, 255), (130, 70, 200, 255),
                    (180, 120, 240, 255), (230, 200, 255, 255)], np.clip(v, 0, 0.999))
    d = draw(a)
    d.ellipse([10, 10, 85, 85], outline=(24, 16, 34, 255))
    a = outline(d.done())
    return glow(a, 47.5, 47.5, 20, (200, 160, 255), 80)


def build():
    return [("meridian/brunnen", [fountain()]), ("meridian/portal", [portal()]),
            ("meridian/orin", [orin()]), ("meridian/haendlerin", [haendlerin()]),
            ("meridian/waechter", [waechter()])]


if __name__ == "__main__":
    groups = build()
    sheet(os.path.join(HERE, "../meridian_vorschau.png"), [[g[1][0] for g in groups]], 4)
    if os.environ.get("NUR_VORSCHAU") != "1":
        save_all(groups)
