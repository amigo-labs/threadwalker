"""Figuren und Objekte von Rostgarten (Welt 3) und Kabinett (Welt 4).

`rostgarten/creep` (24 x 24, 2 Bilder, Animation `lauf`): rostiger Käfer-Automat.
`rostgarten/kern` (32 x 48): der Baum im Herzen des Gartens, mit glühendem Kern im Stamm.
`rostgarten/turm`, `rostgarten/turm_verbunden` (32 x 40): Kupfer-Spule mit Kristall; verbunden
leuchtet der Kristall und Funken springen.
`kabinett/erinnerung` (32 x 32, 2 Bilder, Animation `zucken`): ein Geist aus Augen.
Ein Turm ragt 8 Pixel, der Kern 16 Pixel ins Feld darüber; der Fuß sitzt unten.
Aufruf: `python3 objekte.py` (schreibt nach assets/sprites, Vorschau nach docs/art).
"""
import math
import os
import numpy as np
from pixel import (canvas, draw, tone, noise_fast, ramp, shade, rim_light, outline, glow, rng, save_all,
                   sheet, HERE)


def creep(frame):
    a = canvas(24, 24)
    d = draw(a)
    # Beine: zwei Paare, im Wechsel vor und zurück.
    leg = (58, 40, 34, 255)
    for side in (-1, 1):
        for k, dx in enumerate((-5, 4)):
            swing = (2 if (k + frame) % 2 == 0 else -2)
            x0 = 12 + dx
            d.line([(x0, 15), (x0 + side * 4, 18), (x0 + side * 4 + swing, 21)], fill=leg, width=1)
    # Panzer.
    d.ellipse([4, 5, 19, 18], fill=(150, 66, 40, 255))
    a = d.done()
    m = np.zeros((24, 24), bool)
    m[5:19, 4:20] = a[5:19, 4:20, 3] > 0
    ramp(a, m, [(92, 40, 28, 255), (122, 54, 34, 255), (150, 70, 42, 255), (178, 92, 52, 255)],
         noise_fast(24, 24, 3, 611))
    a = shade(a, mask=m, strength=0.5)
    d = draw(a)
    # Naht in der Mitte, Nieten, Rostflecken.
    d.line([(12, 6), (12, 17)], fill=(70, 30, 22, 255))
    for p in ((7, 9), (16, 9), (8, 15), (15, 15)):
        d.point([p], fill=(212, 170, 120, 255))
    d.point([(9, 12), (14, 7)], fill=(196, 120, 50, 255))
    # Fühler mit Ladefunke.
    d.line([(10, 5), (8, 2 + frame)], fill=(80, 70, 70, 255))
    d.line([(14, 5), (16, 2 + frame)], fill=(80, 70, 70, 255))
    d.point([(8, 2 + frame), (16, 2 + frame)], fill=(255, 200, 90, 255))
    # Augenschlitz.
    d.rectangle([9, 10, 15, 11], fill=(30, 14, 12, 255))
    d.point([(10, 10), (14, 10)], fill=(255, 120, 60, 255))
    return outline(d.done())


def core():
    W, H = 32, 48
    a = canvas(W, H)
    d = draw(a)
    # Wurzeln und Erdhügel unten.
    d.ellipse([3, 38, 28, 46], fill=(78, 56, 40, 255))
    # Stamm.
    d.polygon([(13, 44), (19, 44), (18, 26), (14, 26)], fill=(110, 76, 50, 255))
    d.line([(13, 43), (8, 46)], fill=(96, 66, 44, 255), width=2)
    d.line([(19, 43), (24, 46)], fill=(96, 66, 44, 255), width=2)
    a = d.done()
    a = shade(a, strength=0.45)
    # Krone aus drei Blattballen.
    crown = canvas(W, H)
    dc = draw(crown)
    for box in ([2, 8, 20, 28], [12, 6, 30, 26], [7, 1, 25, 19]):
        dc.ellipse(box, fill=(80, 150, 70, 255))
    crown = dc.done()
    cm = crown[:, :, 3] > 0
    ramp(crown, cm, [(34, 84, 46, 255), (50, 112, 54, 255), (72, 142, 64, 255), (104, 172, 78, 255),
                     (150, 204, 106, 255)], noise_fast(W, H, 6, 621))
    crown = shade(crown, strength=0.55)
    crown = rim_light(crown, (178, 222, 128, 255))
    a[cm] = crown[cm]
    d = draw(a)
    # Rostige Blätter als Akzent, Kern im Stamm.
    r = rng(622)
    for _ in range(6):
        x, y = int(r.integers(5, 27)), int(r.integers(4, 24))
        if a[y, x, 3] > 0:
            d.point([(x, y)], fill=(196, 110, 50, 255))
    d.ellipse([13, 31, 18, 36], fill=(120, 230, 160, 255))
    d.point([(15, 33)], fill=(240, 255, 240, 255))
    a = outline(d.done())
    return glow(a, 15.5, 33.5, 6, (120, 240, 170), 90)


def tower(linked):
    W, H = 32, 40
    a = canvas(W, H)
    d = draw(a)
    # Sockel aus Stein, Säule aus Kupfer mit Spulenwicklung.
    d.rounded_rectangle([5, 31, 26, 38], radius=2, fill=(104, 96, 92, 255))
    d.rectangle([11, 14, 20, 31], fill=(176, 104, 54, 255))
    a = d.done()
    a = shade(a, strength=0.5)
    d = draw(a)
    for y in range(16, 30, 3):
        d.line([(11, y), (20, y)], fill=(222, 152, 84, 255))
        d.line([(11, y + 1), (20, y + 1)], fill=(120, 66, 34, 255))
    d.line([(6, 32), (25, 32)], fill=(150, 142, 136, 255))
    d.point([(8, 35), (23, 35)], fill=(60, 54, 52, 255))
    # Kristall oben in einer Klaue.
    d.polygon([(9, 15), (12, 10), (19, 10), (22, 15)], fill=(120, 72, 40, 255))
    gem = (130, 230, 255, 255) if linked else (70, 120, 150, 255)
    d.polygon([(16, 1), (21, 7), (16, 13), (11, 7)], fill=gem)
    d.polygon([(16, 1), (16, 13), (11, 7)], fill=tone(gem, 0.75))
    d.point([(14, 5)], fill=(255, 255, 255, 255) if linked else (170, 200, 215, 255))
    a = outline(d.done())
    if linked:
        a = glow(a, 16, 7, 9, (140, 230, 255), 120)
        d = draw(a)
        d.line([(9, 6), (6, 9), (8, 11)], fill=(230, 250, 255, 255))
        d.line([(23, 6), (26, 9), (24, 12)], fill=(230, 250, 255, 255))
        a = d.done()
    return a


def memory(frame):
    a = canvas(32, 32)
    d = draw(a)
    # Kopf und Leib, unten in Fransen, die zucken.
    d.ellipse([5, 3, 26, 22], fill=(130, 70, 160, 255))
    d.rectangle([5, 12, 26, 24], fill=(130, 70, 160, 255))
    for k in range(5):
        x = 6 + k * 4
        long = 30 if (k + frame) % 2 == 0 else 27
        d.polygon([(x, 23), (x + 4, 23), (x + 2 + (1 if frame else -1), long)], fill=(130, 70, 160, 255))
    a = d.done()
    m = a[:, :, 3] > 0
    ramp(a, m, [(70, 32, 96, 255), (98, 48, 128, 255), (128, 70, 160, 255), (160, 100, 190, 255),
                (196, 140, 220, 255)], noise_fast(32, 32, 8, 631))
    a = shade(a, strength=0.55)
    d = draw(a)
    # Augen: eingelagerte Erinnerungen, je ein Lid.
    eyes = [(10, 9), (17, 7), (21, 12), (12, 15), (18, 17), (8, 19)] if frame == 0 else \
           [(11, 8), (18, 8), (21, 13), (11, 15), (17, 18), (7, 18)]
    for i, (x, y) in enumerate(eyes):
        d.rectangle([x - 1, y - 1, x + 1, y + 1], fill=(250, 236, 140, 255))
        d.point([(x + (i % 2), y)], fill=(40, 20, 30, 255))
        d.line([(x - 1, y - 2), (x + 1, y - 2)], fill=(70, 32, 96, 255))
    return outline(d.done())


def build():
    return [("rostgarten/creep", [creep(0), creep(1)], [("lauf", 0, 1)]),
            ("rostgarten/kern", [core()]),
            ("rostgarten/turm", [tower(False)]),
            ("rostgarten/turm_verbunden", [tower(True)]),
            ("kabinett/erinnerung", [memory(0), memory(1)], [("zucken", 0, 1)])]


if __name__ == "__main__":
    groups = build()
    sheet(os.path.join(HERE, "../objekte_vorschau.png"), [[f for g in groups for f in g[1]]], 6)
    if os.environ.get("NUR_VORSCHAU") != "1":
        save_all(groups)
