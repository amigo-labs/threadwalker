"""Sprites des Archivs der Gelöschten (Welt 13): drei Fragment-Räume, Kern, Schatten und Vela.

Bildreihenfolge von `archiv/tiles` wie im Spiel: 0 Boden (Sprung), 1 Fels (fest), 2 Flucht,
3 Wacht, 4 Kern (Gespräch und Kampf).
Aufruf: `python3 archiv.py` (schreibt nach assets/sprites/archiv, Vorschau nach docs/art).
"""
import math
import os
import numpy as np
from pixel import (canvas, draw, tone, value_noise, ramp, shade, rim_light, outline, glow, rng,
                   Writer, sheet, HERE)

T = 32
# Farben gelöschter Welten, aus denen das Archiv besteht.
WORLDS = [(150, 90, 70), (80, 130, 100), (90, 100, 160), (160, 140, 80), (130, 90, 150), (80, 140, 150)]


def floor():
    """Dunkler Archivgrund mit Staub und einer schwachen Regalfuge."""
    a = canvas(T, T)
    n = value_noise(T, T, 8, 101)
    ramp(a, np.ones((T, T), bool), [(20, 16, 28, 255), (26, 21, 36, 255), (32, 26, 44, 255), (38, 31, 52, 255)], n)
    d = draw(a)
    d.line([(0, 31), (31, 31)], fill=(46, 38, 60, 255))
    d.line([(0, 15), (31, 15)], fill=(16, 12, 22, 255))
    r = rng(102)
    for _ in range(6):
        x, y = int(r.integers(0, 32)), int(r.integers(0, 32))
        c = WORLDS[int(r.integers(0, len(WORLDS)))]
        d.point([(x, y)], fill=tone(c + (255,), 0.55))
    return d.done()


def rock():
    """Fester Block: gestapelte Bruchstücke gelöschter Welten, jedes mit Licht und Kante."""
    a = canvas(T, T, (14, 10, 18, 255))
    r = rng(111)
    order = r.permutation(len(WORLDS))
    for k, (x0, y0, x1, y1) in enumerate([(0, 0, 15, 15), (16, 0, 31, 15), (0, 16, 15, 31), (16, 16, 31, 31)]):
        c = WORLDS[int(order[k])] + (255,)
        m = np.zeros((T, T), bool)
        m[y0 + 1:y1, x0 + 1:x1] = True
        n = value_noise(T, T, 8, int(r.integers(0, 1000)))
        ramp(a, m, [tone(c, 0.7), tone(c, 0.82), tone(c, 0.94), tone(c, 1.04)], n)
        a[y0 + 1, x0 + 1:x1] = tone(c, 1.3)
        a[y0 + 1:y1, x0 + 1] = tone(c, 1.18)
        a[y1 - 1, x0 + 1:x1] = tone(c, 0.55)
        a[y0 + 1:y1, x1 - 1] = tone(c, 0.6)
        d = draw(a)
        # Eine Schublade des Archivs: Fuge und Griff.
        cy = (y0 + y1) // 2
        d.line([(x0 + 2, cy), (x1 - 2, cy)], fill=tone(c, 0.5))
        d.line([(x0 + 2, cy + 1), (x1 - 2, cy + 1)], fill=tone(c, 1.15))
        cx = (x0 + x1) // 2
        d.rectangle([cx - 2, cy - 4, cx + 2, cy - 3], fill=tone(c, 0.45))
        d.point([(cx - 2, cy - 4)], fill=tone(c, 1.4))
        a = d.done()
    a[0, :] = (232, 222, 204, 255)
    a[1, :] = (150, 140, 130, 255)
    return a


def flight():
    """Datenraster: dunkelblau mit leuchtenden Linien und Bitspuren."""
    a = canvas(T, T)
    n = value_noise(T, T, 8, 121)
    ramp(a, np.ones((T, T), bool), [(6, 10, 26, 255), (9, 15, 34, 255), (12, 20, 42, 255), (16, 26, 52, 255)], n)
    d = draw(a)
    d.line([(0, 0), (31, 0)], fill=(30, 60, 120, 255))
    d.line([(0, 0), (0, 31)], fill=(30, 60, 120, 255))
    d.line([(0, 16), (31, 16)], fill=(18, 34, 72, 255))
    d.line([(16, 0), (16, 31)], fill=(18, 34, 72, 255))
    r = rng(122)
    for _ in range(5):
        x, y = int(r.integers(2, 30)), int(r.integers(2, 30))
        d.line([(x, y), (x + 2, y)], fill=(60, 120, 210, 255))
    d.point([(0, 0), (16, 16)], fill=(140, 200, 255, 255))
    return d.done()


def watch():
    """Abgetretener Steinboden der Wacht; feine Risse laufen über den Kachelrand."""
    a = canvas(T, T)
    n = value_noise(T, T, 8, 131)
    ramp(a, np.ones((T, T), bool), [(32, 26, 26, 255), (37, 30, 30, 255), (42, 34, 33, 255), (47, 38, 37, 255)], n)
    d = draw(a)
    d.line([(0, 31), (31, 31)], fill=(28, 22, 22, 255))
    d.line([(31, 0), (31, 31)], fill=(28, 22, 22, 255))
    d.line([(0, 9), (5, 11), (9, 10)], fill=(26, 20, 20, 255))
    d.line([(22, 0), (23, 4), (27, 6)], fill=(26, 20, 20, 255))
    d.point([(14, 20), (25, 24)], fill=(56, 46, 44, 255))
    d.point([(8, 26)], fill=(60, 50, 46, 255))
    return d.done()


def core_floor():
    """Leere um den Kern: dunkler Nebel, wenige schwache Sterne."""
    a = canvas(T, T)
    n = value_noise(T, T, 8, 141)
    ramp(a, np.ones((T, T), bool), [(6, 3, 12, 255), (9, 5, 16, 255), (12, 7, 21, 255), (16, 9, 26, 255)], n)
    d = draw(a)
    d.point([(5, 22)], fill=(150, 136, 190, 255))
    d.point([(23, 9)], fill=(96, 86, 130, 255))
    d.point([(17, 28)], fill=(70, 50, 80, 255))
    d.point([(28, 18)], fill=(60, 80, 110, 255))
    return d.done()


def shadow(gold=False):
    """Schatten einer gelöschten Seele: Kapuze, zerrissener Saum, zwei Augen."""
    a = canvas(32, 48)
    d = draw(a)
    d.ellipse([8, 4, 24, 22], fill=(52, 42, 78, 255))
    d.polygon([(5, 46), (8, 18), (24, 18), (27, 46), (23, 41), (19, 46), (16, 40), (13, 46), (9, 41)],
              fill=(52, 42, 78, 255))
    a = d.done()
    a = shade(a, strength=0.6)
    d = draw(a)
    d.ellipse([11, 9, 21, 19], fill=(16, 10, 26, 255))
    d.point([(13, 14), (18, 14)], fill=(240, 236, 255, 255))
    d.point([(14, 14), (19, 14)], fill=(160, 150, 230, 255))
    d.line([(12, 24), (14, 40)], fill=(40, 32, 62, 255))
    d.line([(20, 24), (19, 40)], fill=(40, 32, 62, 255))
    if gold:
        d.polygon([(16, 25), (21, 31), (16, 37), (11, 31)], fill=(250, 210, 100, 255))
        d.polygon([(16, 27), (19, 31), (16, 35), (13, 31)], fill=(255, 240, 180, 255))
        d.point([(15, 28)], fill=(255, 255, 255, 255))
    a = rim_light(d.done(), (120, 104, 170, 255))
    a = outline(a)
    if gold:
        a = glow(a, 16, 31, 14, (255, 220, 120), 90)
    return a


def core():
    """Der Kern: ein facettierter Kristall mit Licht im Inneren."""
    a = canvas(48, 48)
    d = draw(a)
    d.polygon([(24, 3), (40, 18), (36, 40), (24, 45), (12, 40), (8, 18)], fill=(110, 170, 230, 255))
    a = d.done()
    a = shade(a, strength=0.55)
    d = draw(a)
    d.line([(24, 3), (24, 45)], fill=(170, 220, 250, 255))
    d.line([(8, 18), (24, 24), (40, 18)], fill=(80, 130, 200, 255))
    d.line([(12, 40), (24, 32), (36, 40)], fill=(80, 130, 200, 255))
    d.polygon([(24, 14), (30, 24), (24, 34), (18, 24)], fill=(220, 245, 255, 255))
    d.point([(23, 20), (22, 22)], fill=(255, 255, 255, 255))
    d.line([(11, 18), (14, 12)], fill=(230, 245, 255, 255))
    a = outline(d.done())
    return glow(a, 24, 24, 24, (120, 190, 255), 110)


def shard():
    """Archiv-Splitter: ein schlankes Prisma, in dem die Weltfarben liegen."""
    a = canvas(32, 32)
    d = draw(a)
    d.polygon([(16, 2), (23, 14), (16, 30), (9, 14)], fill=(214, 218, 236, 255))
    a = d.done()
    a = shade(a, strength=0.45)
    d = draw(a)
    for i, c in enumerate(WORLDS):
        y = 11 + i * 2
        half = 5 - abs(i - 2.5) * 0.8
        d.line([(16 - half, y), (16 + half, y + 1)], fill=c + (255,))
    d.line([(16, 2), (16, 30)], fill=(255, 255, 255, 255))
    d.line([(9, 14), (16, 16), (23, 14)], fill=(150, 156, 190, 255))
    d.point([(13, 8), (12, 10)], fill=(255, 255, 255, 255))
    a = outline(d.done())
    return glow(a, 16, 16, 16, (255, 255, 255), 80)


def orb():
    """Datenkugel: rot glühend mit dunklem Rand, damit man sie kommen sieht."""
    a = canvas(16, 16)
    d = draw(a)
    d.ellipse([2, 2, 13, 13], fill=(230, 70, 110, 255))
    d.ellipse([4, 4, 11, 11], fill=(255, 130, 160, 255))
    d.ellipse([6, 5, 9, 8], fill=(255, 230, 240, 255))
    d.point([(6, 5)], fill=(255, 255, 255, 255))
    a = shade(d.done(), strength=0.5)
    d = draw(a)
    d.point([(6, 5), (7, 5)], fill=(255, 255, 255, 255))
    a = outline(d.done())
    return a


def knot():
    """Fadenknoten: verschlungene leuchtende Fäden."""
    a = canvas(32, 32)
    d = draw(a)
    d.ellipse([6, 6, 26, 26], fill=(120, 70, 30, 255))
    d.ellipse([9, 9, 23, 23], fill=(176, 104, 40, 255))
    for k in range(3):
        ang = k * math.pi / 3
        x0, y0 = 16 + 9 * math.cos(ang), 16 + 9 * math.sin(ang)
        x1, y1 = 16 - 9 * math.cos(ang), 16 - 9 * math.sin(ang)
        d.line([(x0, y0), (x1, y1)], fill=(255, 210, 120, 255), width=2)
    d.ellipse([13, 13, 19, 19], fill=(255, 240, 200, 255))
    d.point([(15, 15)], fill=(255, 255, 255, 255))
    a = outline(d.done())
    return glow(a, 16, 16, 16, (255, 180, 80), 100)


def exit_portal():
    """Ausgang: ovales Tor mit Wirbel."""
    a = canvas(32, 32)
    d = draw(a)
    d.ellipse([6, 1, 26, 31], fill=(120, 100, 190, 255))
    d.ellipse([9, 4, 23, 28], fill=(70, 50, 140, 255))
    for i, c in enumerate([(110, 90, 200), (160, 140, 240), (210, 200, 255)]):
        d.arc([10 + i * 2, 6 + i * 3, 22 - i * 2, 26 - i * 3], 30 + i * 40, 250 + i * 40, fill=c + (255,))
    d.ellipse([14, 13, 18, 19], fill=(240, 236, 255, 255))
    a = d.done()
    a = rim_light(a, (190, 176, 250, 255))
    a = outline(a)
    return glow(a, 16, 16, 16, (160, 140, 255), 60)


def vela():
    """Vela: eine Weberin in einem Mantel aus archivierten Welten; Fäden laufen von ihren Händen."""
    a = canvas(96, 96)
    d = draw(a)
    # Fäden hinter ihr (deckend, damit sie einen Umriss bekommen).
    for k in range(7):
        ang = math.radians(-160 + k * 23)
        x1, y1 = 48 + 46 * math.cos(ang), 46 + 40 * math.sin(ang)
        d.line([(48, 40), (x1, y1)], fill=(150, 130, 210, 255), width=1)
    # Mantel.
    d.polygon([(48, 18), (70, 34), (80, 90), (64, 84), (48, 92), (32, 84), (16, 90), (26, 34)],
              fill=(46, 34, 80, 255))
    # Archivierte Welten im Mantel.
    r = rng(171)
    for i in range(14):
        x, y = int(r.integers(28, 66)), int(r.integers(44, 84))
        c = WORLDS[i % len(WORLDS)]
        d.rectangle([x, y, x + 4, y + 4], fill=c + (255,))
    a = d.done()
    a = shade(a, strength=0.5)
    d = draw(a)
    # Kapuze und Gesicht im Schatten.
    d.ellipse([34, 10, 62, 40], fill=(58, 44, 98, 255))
    d.ellipse([39, 17, 57, 39], fill=(14, 8, 24, 255))
    d.ellipse([42, 24, 46, 28], fill=(190, 230, 255, 255))
    d.ellipse([50, 24, 54, 28], fill=(190, 230, 255, 255))
    d.point([(43, 25), (51, 25)], fill=(255, 255, 255, 255))
    # Arme mit Fäden zu den Händen.
    d.line([(30, 44), (16, 56), (10, 50)], fill=(70, 54, 120, 255), width=4)
    d.line([(66, 44), (80, 56), (86, 50)], fill=(70, 54, 120, 255), width=4)
    d.ellipse([6, 46, 13, 53], fill=(210, 200, 240, 255))
    d.ellipse([83, 46, 90, 53], fill=(210, 200, 240, 255))
    # Der Kern auf ihrer Brust.
    d.polygon([(48, 44), (54, 52), (48, 60), (42, 52)], fill=(120, 190, 255, 255))
    d.polygon([(48, 47), (51, 52), (48, 57), (45, 52)], fill=(230, 248, 255, 255))
    a = rim_light(d.done(), (120, 100, 180, 255))
    a = outline(a)
    return glow(a, 48, 52, 30, (140, 160, 255), 60)


def build():
    tiles = [floor(), rock(), flight(), watch(), core_floor()]
    singles = [("archiv/schatten", shadow()), ("archiv/schatten_gold", shadow(True)), ("archiv/kern", core()),
               ("archiv/splitter", shard()), ("archiv/datenkugel", orb()), ("archiv/knoten", knot()),
               ("archiv/ausgang", exit_portal()), ("archiv/vela", vela())]
    return tiles, singles


if __name__ == "__main__":
    tiles, singles = build()
    sheet(os.path.join(HERE, "../archiv_vorschau.png"), [tiles, [f for _, f in singles]], 5)
    if os.environ.get("NUR_VORSCHAU") != "1":
        w = Writer()
        w.save("archiv/tiles", tiles)
        for name, f in singles:
            w.save(name, [f])
        w.close()
