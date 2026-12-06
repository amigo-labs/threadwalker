"""Übernimmt die Gemini-Entwürfe (`docs/art/gemini/antwort/*.jpg`) als Sprites.

Gemini hat die Kontaktbögen aus `docs/art/gemini/` neu gezeichnet, aber als große JPEGs mit
Magenta-Grund, nicht im Pixelraster. Dieses Skript schneidet jedes Sprite aus (Kasten in
Pixeln des JPEGs), stellt Magenta frei, verkleinert flächengemittelt auf die Originalgröße,
begrenzt die Palette und speichert als `.aseprite`. Was Gemini nicht oder unbrauchbar geliefert
hat, bleibt unverändert (siehe Spec `sprites-gemini.md`, Tabelle „Übernommen / nicht übernommen“).
Aufruf: `python3 gemini.py` (schreibt nach assets/sprites, Vorschau nach docs/art).
"""
import os
import numpy as np
from PIL import Image
from pixel import save_all, sheet, OUTLINE, HERE

SRC = os.path.normpath(os.path.join(HERE, "../gemini/antwort"))
COLOURS = 32
_cache = {}


def src(name):
    if name not in _cache:
        _cache[name] = np.array(Image.open(os.path.join(SRC, name + ".jpg")).convert("RGB"))
    return _cache[name]


def magenta(rgb):
    r, g, b = (rgb[:, :, i].astype(int) for i in range(3))
    return (np.minimum(r, b) - g > 70) & (np.abs(r - b) < 110)


def background(mag):
    """Nur Magenta, das mit dem Rand verbunden ist, ist Grund; eingeschlossenes Rosa (Leuchten
    in einem Portal) bleibt Teil der Form."""
    bg = np.zeros_like(mag)
    bg[0, :], bg[-1, :], bg[:, 0], bg[:, -1] = mag[0, :], mag[-1, :], mag[:, 0], mag[:, -1]
    while True:
        n = bg.copy()
        n[1:, :] |= bg[:-1, :]
        n[:-1, :] |= bg[1:, :]
        n[:, 1:] |= bg[:, :-1]
        n[:, :-1] |= bg[:, 1:]
        n &= mag
        if (n == bg).all():
            return bg
        bg = n


def darken_edge(a, colour=OUTLINE):
    """Äußerste deckende Pixel dunkel; anders als `pixel.darken_edge` zählt auch der Bildrand als
    außen (die Figuren stehen unten auf dem Rand)."""
    m = np.pad(a[:, :, 3] >= 200, 1)
    inner = m[1:-1, 1:-1] & m[:-2, 1:-1] & m[2:, 1:-1] & m[1:-1, :-2] & m[1:-1, 2:]
    out = a.copy()
    out[m[1:-1, 1:-1] & ~inner] = colour
    return out


def erode(m, n):
    for _ in range(n):
        k = m.copy()
        k[1:, :] &= m[:-1, :]
        k[:-1, :] &= m[1:, :]
        k[:, 1:] &= m[:, :-1]
        k[:, :-1] &= m[:, 1:]
        m = k
    return m


def quantize(a, n=COLOURS):
    """Palette auf höchstens n Farben, Alpha bleibt hart."""
    rgb = Image.fromarray(np.ascontiguousarray(a[:, :, :3]), "RGB")
    q = np.array(rgb.quantize(n, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).convert("RGB"))
    out = a.copy()
    out[:, :, :3] = q
    out[a[:, :, 3] == 0] = 0
    return out


def cut(sheet_name, box, erode_px=2):
    """RGBA-Ausschnitt mit freigestelltem Magenta, auf den Inhalt beschnitten."""
    x0, y0, x1, y1 = box
    rgb = src(sheet_name)[y0:y1, x0:x1]
    m = erode(~background(magenta(rgb)), erode_px)
    ys, xs = np.where(m)
    rgb, m = rgb[ys.min():ys.max() + 1, xs.min():xs.max() + 1], m[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    return np.dstack([rgb, m.astype(np.uint8) * 255])


def shrink(a, w, h):
    """Flächengemittelt verkleinern (vormultipliziert), Alpha bei 50 % hart schneiden."""
    al = a[:, :, 3:4].astype(float) / 255
    pre = Image.fromarray((a[:, :, :3] * al).astype(np.uint8), "RGB").resize((w, h), Image.BOX)
    am = np.array(Image.fromarray(a[:, :, 3], "L").resize((w, h), Image.BOX)).astype(float) / 255
    rgb = np.array(pre).astype(float) / np.maximum(am, 1e-3)[:, :, None]
    out = np.zeros((h, w, 4), np.uint8)
    keep = am >= 0.5
    out[keep, :3] = np.clip(rgb[keep], 0, 255)
    out[keep, 3] = 255
    return out


def fit(pieces, w, h, anchor="bottom", rot=0, flip=False, light=False, each=False):
    """Einzelne Bilder einer Animation mit gemeinsamem Maßstab ins Feld w x h setzen (`each`: jedes
    Bild füllt das Feld für sich). Figuren bekommen einen dunklen Rand innerhalb der Form,
    Licht (`light`) nicht."""
    pieces = [np.rot90(p, rot) if rot else p for p in pieces]
    pieces = [p[:, ::-1] if flip else p for p in pieces]
    common = min(min(w / p.shape[1], h / p.shape[0]) for p in pieces)
    out = []
    for p in pieces:
        s = min(w / p.shape[1], h / p.shape[0]) if each else common
        pw, ph = max(1, round(p.shape[1] * s)), max(1, round(p.shape[0] * s))
        small = quantize(shrink(p, pw, ph))
        f = np.zeros((h, w, 4), np.uint8)
        x = (w - pw) // 2
        y = h - ph if anchor == "bottom" else (h - ph) // 2
        f[y:y + ph, x:x + pw] = small
        out.append(f if light else darken_edge(f))
    return out


def sprite(sheet_name, boxes, w, h, **kw):
    erode_px = kw.pop("erode", 2)
    return fit([cut(sheet_name, b, erode_px) for b in boxes], w, h, **kw)


def tile(sheet_name, box, inset=8, flip=False, size=32):
    """Voll deckende Kachel: mittiges Quadrat aus dem Kasten, ohne Rahmen."""
    x0, y0, x1, y1 = box
    x0, y0, x1, y1 = x0 + inset, y0 + inset, x1 - inset, y1 - inset
    s = min(x1 - x0, y1 - y0)
    cx, cy = (x0 + x1) // 2, (y0 + y1) // 2
    rgb = src(sheet_name)[cy - s // 2:cy - s // 2 + s, cx - s // 2:cx - s // 2 + s]
    if flip:
        rgb = rgb[:, ::-1]
    small = np.array(Image.fromarray(np.ascontiguousarray(rgb), "RGB").resize((size, size), Image.BOX))
    return quantize(np.dstack([small, np.full((size, size), 255, np.uint8)]))


def tile_below(sheet_name, box, label_h):
    """Kachel, in deren oberem Rand Gemini eine Beschriftung geschrieben hat: Quadrat von unten."""
    x0, y0, x1, y1 = box
    s = min(x1 - x0, y1 - y0 - label_h) - 12
    cx = (x0 + x1) // 2
    return tile(sheet_name, (cx - s // 2, y1 - 6 - s, cx - s // 2 + s, y1 - 6), inset=0)


def resize_bg(rgb, w=640, h=360):
    small = np.array(Image.fromarray(np.ascontiguousarray(rgb), "RGB").resize((w, h), Image.BOX))
    return quantize(np.dstack([small, np.full((h, w), 255, np.uint8)]), 64)


# --- Hintergründe -----------------------------------------------------------------------------

def kippfels_bg():
    return resize_bg(src("kippfels_hintergrund"))


def amboss_bg():
    """Ränder mit Gemini-Zeilennummern weg, Amboss aus dem Bild (das Spiel zeichnet ihn selbst),
    Bodenkante auf Zeile 247 gelegt."""
    a = src("amboss_hintergrund")[:, 85:2490].copy()
    # Amboss samt Klotz durch das gespiegelte Nachbarstück links ersetzen.
    ax0, ax1, ay0, ay1 = 1060 - 85, 1500 - 85, 920, 1300
    wdt = ax1 - ax0
    a[ay0:ay1, ax0:ax1] = a[ay0:ay1, ax0 - wdt:ax0][:, ::-1]
    floor_src, floor_dst = 1124, 247
    rows = np.concatenate([np.linspace(0, floor_src - 1, floor_dst),
                           np.linspace(floor_src, a.shape[0] - 1, 360 - floor_dst)]).astype(int)
    h_scaled = a[rows]
    small = np.array(Image.fromarray(np.ascontiguousarray(h_scaled), "RGB").resize((640, 360), Image.BOX))
    return quantize(np.dstack([small, np.full((360, 640), 255, np.uint8)]), 64)


def frequenz_bg():
    """Außen die Schallringe, innen Geminis Spektrogramm samt Rahmen genau aufs Spielfeld
    (480 x 270 bei 80, 45) gelegt."""
    full = src("frequenz_hintergrund")
    out = np.array(Image.fromarray(full, "RGB").resize((640, 360), Image.BOX))
    inner = full[326:1113, 625:1947]
    out[41:319, 76:564] = np.array(Image.fromarray(np.ascontiguousarray(inner), "RGB").resize((488, 278), Image.BOX))
    return quantize(np.dstack([out, np.full((360, 640), 255, np.uint8)]), 64)


# --- Sprites je Welt --------------------------------------------------------------------------

def meridian():
    M = "meridian"
    t = [tile(M, (36, 1048, 340, 1364)), tile(M, (356, 1048, 664, 1364)), tile(M, (676, 1048, 984, 1364)),
         tile(M, (1000, 1048, 1444, 1364)), tile(M, (1856, 1048, 2168, 1364)), tile(M, (2180, 1048, 2496, 1364))]
    return [("meridian/tiles", t),
            ("meridian/brunnen", sprite(M, [(548, 64, 1188, 484)], 128, 96, anchor="center")),
            ("meridian/portal", sprite(M, [(1412, 28, 1868, 484)], 96, 96, anchor="center")),
            ("meridian/haendlerin", sprite(M, [(516, 528, 728, 972)], 64, 64)),
            ("meridian/orin", sprite(M, [(1184, 524, 1400, 972)], 64, 64)),
            ("meridian/waechter", sprite(M, [(1840, 512, 2040, 944)], 64, 64))]


def inverse_meridian():
    S = "inverse_meridian"
    return [("inverse_meridian/bank", sprite(S, [(216, 252, 1140, 1144)], 32, 32)),
            ("inverse_meridian/truhe", sprite(S, [(1524, 340, 2340, 1144)], 32, 32))]


def kippfels():
    K = "kippfels"
    t = [tile(K, (1063, 1095, 1259, 1369), inset=4), tile(K, (1284, 1095, 1525, 1369), inset=4),
         tile(K, (1549, 1095, 1812, 1369), inset=4)]
    spikes = fit([cut(K, (1822, 1086, 2108, 1378))], 32, 32, light=True)[0]
    return [("kippfels/tiles", t + [spikes]),
            ("kippfels/hintergrund", [kippfels_bg()]),
            ("kippfels/anker", sprite(K, [(64, 1108, 220, 1276)], 16, 16, anchor="center")),
            ("kippfels/anker_nah", sprite(K, [(392, 1108, 552, 1276)], 16, 16, anchor="center")),
            ("kippfels/kristall", sprite(K, [(780, 1108, 976, 1352)], 32, 32)),
            ("kippfels/wegpunkt", sprite(K, [(2196, 1088, 2477, 1378)], 32, 32))]


def rostgarten():
    R = "rostgarten"
    t = [tile(R, (816, 112, 1104, 384)), tile(R, (1124, 112, 1404, 384)), tile(R, (1124, 404, 1404, 676)),
         tile(R, (1124, 700, 1408, 976)), path(tile(R, (1424, 112, 1700, 384))), path(tile(R, (1424, 700, 1700, 976)))]
    return [("rostgarten/tiles", t),
            ("rostgarten/creep", sprite(R, [(56, 80, 316, 364), (364, 96, 676, 364)], 24, 24), [("lauf", 0, 1)]),
            ("rostgarten/kern", sprite(R, [(48, 536, 688, 1400)], 32, 48)),
            ("rostgarten/turm", sprite(R, [(1776, 76, 2072, 608)], 32, 40)),
            ("rostgarten/turm_verbunden", [linked(sprite(R, [(1776, 76, 2072, 608)], 32, 40)[0])])]


def linked(f):
    """Geminis verbundener Turm ist ein Paar mit Blitz dazwischen; als Einzelsprite wird der freie
    Turm aufgehellt, der Kristall leuchtet."""
    out = glowing(f)
    lit = out[:, :, 3] > 0
    out[lit, :3] = np.clip(out[lit, :3].astype(int) * 1.15 + 6, 0, 255).astype(np.uint8)
    out = darken_edge(out)
    return out


def glowing(f):
    """Kristall und Funken des verbundenen Turms heller: türkise Pixel leuchten auf."""
    out = f.copy()
    rgb = out[:, :, :3].astype(int)
    cyan = (out[:, :, 3] > 0) & (rgb[:, :, 1] > rgb[:, :, 0] + 10) & (rgb[:, :, 2] > rgb[:, :, 0] + 10)
    out[cyan, :3] = np.clip(rgb[cyan] * 1.6 + 40, 0, 255).astype(np.uint8)
    return out


def path(t):
    """Geminis Schotter ist kaum dunkler als die Erde; der Pfad muss klar als Weg erkennbar sein."""
    out = t.copy()
    out[:, :, :3] = (out[:, :, :3] * 0.62).astype(np.uint8)
    return out


def kabinett():
    K = "kabinett"
    t = [tile(K, (1256, 160, 1560, 556)), tile(K, (1576, 160, 1884, 556)), tile(K, (1900, 160, 2208, 556)),
         tile(K, (1900, 160, 2208, 556), flip=True),
         tile(K, (40, 816, 440, 1236), inset=4), tile(K, (460, 816, 848, 1236), inset=4),
         tile(K, (860, 816, 1256, 1236), inset=4)]
    return [("kabinett/tiles", t),
            ("kabinett/erinnerung", sprite(K, [(84, 172, 376, 552), (480, 172, 772, 552)], 32, 32),
             [("zucken", 0, 1)]),
            ("kabinett/schnitt", sprite(K, [(860, 196, 1128, 476)], 32, 32, anchor="center", light=True))]


def meer():
    M = "meer"
    xs = [(20, 256), (268, 504), (512, 748), (756, 984), (996, 1236), (1244, 1484), (1492, 1732),
          (1744, 1988), (1996, 2240), (2252, 2492)]
    t = [tile(M, (x0, 508, x1, 748), inset=4) for x0, x1 in xs]
    return [("meer/tiles", t),
            ("meer/wache", sprite(M, [(156, 860, 348, 1364), (616, 876, 828, 1364)], 64, 64),
             [("stand", 0, 0), ("lauf", 1, 1)]),
            ("meer/laterne_an", sprite(M, [(488, 80, 636, 404)], 32, 48)),
            ("meer/laterne_aus", sprite(M, [(872, 80, 960, 404)], 32, 48)),
            ("meer/koralle", sprite(M, [(80, 88, 220, 276)], 32, 32)),
            ("meer/steg_schatten", sprite(M, [(1252, 52, 1488, 104)], 32, 7, anchor="center"))]


def amboss():
    A = "amboss"
    return [("amboss/hintergrund", [amboss_bg()]),
            ("amboss/werkstueck_0", sprite(A, [(1672, 80, 1868, 120)], 22, 5, anchor="center", erode=1, light=True)),
            ("amboss/werkstueck_1", sprite(A, [(1984, 72, 2180, 128)], 22, 5, anchor="center", erode=1, light=True)),
            ("amboss/werkstueck_2", sprite(A, [(2276, 76, 2484, 124)], 22, 5, anchor="center", erode=1, light=True))]


def sporenwolke():
    S = "sporenwolke"
    xs = [(16, 256), (272, 512), (528, 768), (780, 1024), (1036, 1280), (1292, 1528), (1544, 1784),
          (1800, 2044), (2060, 2304), (2320, 2560)]
    top = [tile_below(S, (x0, 12, x1, 244), 50) for x0, x1 in xs]
    dark = top[9].copy()
    dark[:, :, :3] = (dark[:, :, :3] * 0.3).astype(np.uint8)
    # Moosboden: nur die beiden Wurzel-Kacheln (gleiche Grundfarbe), je auch gespiegelt; die
    # übrigen Gemini-Böden wechselten Farbe und Helligkeit und ergaben ein Schachbrett.
    moss = [top[3], top[4], np.ascontiguousarray(top[3][:, ::-1]), np.ascontiguousarray(top[4][:, ::-1])]
    tiles = moss + [top[5], dark, top[2], top[7]]

    def hop(name, box):
        f = sprite(S, [box], 24, 24)[0]
        up = np.zeros_like(f)
        up[:-2] = f[2:]
        return (name, [f, up], [("huepf", 0, 1)])
    return [("sporenwolke/tiles", tiles),
            ("sporenwolke/pilz_0", sprite(S, [(28, 272, 240, 480)], 32, 48)),
            ("sporenwolke/pilz_1", sprite(S, [(828, 264, 980, 492)], 32, 48)),
            ("sporenwolke/pilz_2", sprite(S, [(576, 300, 720, 488)], 32, 48)),
            hop("sporenwolke/symbiont_0", (100, 900, 220, 990)),
            hop("sporenwolke/symbiont_1", (455, 845, 545, 955)),
            hop("sporenwolke/symbiont_2", (795, 880, 925, 985))] + koeder_and_nester()


def frequenz():
    F = "frequenz"
    static = sprite(F, [(196, 1164, 344, 1304), (756, 1150, 900, 1300), (1270, 1130, 1470, 1330)],
                    48, 40, anchor="center", each=True, erode=1)
    static[2] = np.ascontiguousarray(static[2][::-1, ::-1])
    return [("frequenz/hintergrund", [frequenz_bg()]),
            ("frequenz/dissonanz", sprite(F, [(120, 100, 400, 336), (600, 40, 1092, 416)], 24, 24, anchor="center")),
            ("frequenz/licht", sprite(F, [(140, 500, 400, 640)], 24, 24, anchor="center", erode=0, light=True)),
            ("frequenz/static", static),
            ("frequenz/schuss_stark", sprite(F, [(1110, 780, 1634, 1034)], 8, 16, anchor="center", rot=1, light=True)),
            ("frequenz/schuss_schwach", sprite(F, [(200, 860, 348, 948)], 4, 10, anchor="center", rot=1))]


def knochenhain():
    K = "knochenhain"
    # Boden: die Moos-Kachel und Spiegelungen; Geminis drei Böden im Wechsel ergaben ein Schachbrett.
    moss = tile(K, (464, 88, 848, 404))
    tree, gate = knochenhain_old_tiles(moss)
    t = [moss, np.ascontiguousarray(moss[:, ::-1]), np.ascontiguousarray(moss[::-1]),
         tree, gate, tile(K, (1308, 88, 1692, 404))]
    return [("knochenhain/tiles", t), ("knochenhain/urbaum", [urbaum()]),
            ("knochenhain/barrikade", sprite(K, [(1388, 532, 2136, 956)], 32, 32)),
            ("knochenhain/feuer", sprite(K, [(100, 1180, 280, 1420), (408, 1180, 584, 1420)], 32, 48),
             [("brennt", 0, 1)]),
            ("knochenhain/wurzel", sprite(K, [(1388, 1188, 1624, 1360), (1744, 1192, 2024, 1360)], 32, 32),
             [("kriecht", 0, 1)])]


def parlament():
    P = "parlament"
    boxes = {"bomber": (318, 174, 662, 618), "heiler": (1150, 166, 1438, 614),
             "schatten": (1918, 166, 2238, 618), "sevra": (302, 818, 710, 1262),
             "spaeher": (1150, 818, 1486, 1266), "sturm": (1922, 818, 2346, 1262)}
    return [(f"parlament/{n}", sprite(P, [b], 32, 32)) for n, b in boxes.items()] + parlament_tiles()


def glaszeit():
    G = "glaszeit"
    return [("glaszeit/kristall_kind", sprite(G, [(1656, 1020, 1872, 1324)], 32, 48)),
            ("glaszeit/kristall_klang", sprite(G, [(2188, 1008, 2372, 1324)], 32, 48))]


def archiv():
    A = "archiv"
    t = [tile(A, (x0, 4, x1, 356), inset=10) for x0, x1 in
         ((12, 364), (380, 732), (744, 1100), (1112, 1464), (1480, 1832))]
    return [("archiv/tiles", t),
            ("archiv/ausgang", sprite(A, [(60, 440, 452, 848)], 32, 32)),
            ("archiv/datenkugel", sprite(A, [(616, 440, 944, 836)], 16, 16, anchor="center")),
            ("archiv/kern", sprite(A, [(1092, 440, 1468, 844)], 48, 48)),
            ("archiv/knoten", sprite(A, [(1576, 448, 1968, 844)], 32, 32, anchor="center")),
            ("archiv/schatten", sprite(A, [(144, 984, 424, 1352)], 32, 48)),
            ("archiv/schatten_gold", sprite(A, [(676, 984, 952, 1352)], 32, 48)),
            ("archiv/splitter", sprite(A, [(1336, 984, 1488, 1332)], 32, 32)),
            ("archiv/vela", [vela()])]


# --- Angleichen: Sprites ohne passende Gemini-Vorlage im Gemini-Stil ---------------------------

def hue_shift(f, hue, min_sat=0.35):
    """Farbige Pixel (Sättigung ab `min_sat`) auf den Farbton `hue` (0–1) drehen, Helligkeit bleibt."""
    rgb = f[:, :, :3].astype(float) / 255
    mx, mn = rgb.max(2), rgb.min(2)
    sat = np.where(mx > 0, (mx - mn) / np.maximum(mx, 1e-6), 0)
    sel = (f[:, :, 3] > 0) & (sat >= min_sat)
    hsv = np.array(Image.fromarray(np.ascontiguousarray(f[:, :, :3]), "RGB").convert("HSV")).astype(int)
    hsv[sel, 0] = int(hue * 255)
    out = f.copy()
    out[:, :, :3] = np.array(Image.fromarray(hsv.astype(np.uint8), "HSV").convert("RGB"))
    out[~sel, :3] = f[~sel, :3]
    return out


BONE = np.array([214, 200, 168])


def boneify(frame, mask):
    """Flache Knochenformen der alten Sprites wie Geminis Knochen: Grundton Elfenbein, Licht von oben
    links in vier Stufen, Maserung, dunkler Rand."""
    from pixel import shade, value_noise
    h, w = mask.shape
    out = frame.copy()
    n = value_noise(w, h, 3, 990)
    tone = BONE[None, None, :] * (0.88 + 0.2 * n[:, :, None])
    out[mask, :3] = np.clip(tone[mask], 0, 255).astype(np.uint8)
    out[mask, 3] = 255
    out = shade(out, mask=mask, strength=0.5)
    edge = mask & ~(np.pad(mask, 1)[:-2, 1:-1] & np.pad(mask, 1)[2:, 1:-1] & np.pad(mask, 1)[1:-1, :-2]
                    & np.pad(mask, 1)[1:-1, 2:])
    out[edge] = (58, 46, 34, 255)
    return out


def basis(name, w, h):
    """Alte Form als rohe RGBA-Bytes aus `basis/` (Stand vor sprites-gemini), damit ein erneuter Lauf
    nicht auf schon angeglichenen Dateien aufbaut."""
    raw = open(os.path.join(HERE, "basis", f"{name}.rgba"), "rb").read()
    return np.frombuffer(raw, np.uint8).reshape(h, w, 4).copy()


def vela():
    """Gemini zeichnete statt Vela eine Laterne. Velas alte Form bleibt, ihr Mantel bekommt Geminis
    Machart: Stoffmaserung, Licht von oben links, Falten."""
    from pixel import shade, value_noise
    v = basis("archiv_vela", 96, 96)
    rgb = v[:, :, :3].astype(float)
    lum = rgb @ np.array([0.2126, 0.7152, 0.0722]) / 255
    mx, mn = rgb.max(2), rgb.min(2)
    sat = (mx - mn) / np.maximum(mx, 1)
    cand = (v[:, :, 3] > 0) & (lum > 0.1) & (lum < 0.45) & (sat < 0.6)
    base = np.median(rgb[cand], axis=0)
    robe = cand & (np.abs(rgb - base).sum(2) < 50)  # nur der Mantelstoff, nicht Fragmente und Kristall
    n = value_noise(96, 96, 4, 991) * 0.6 + value_noise(96, 96, 2, 992) * 0.4
    yy, xx = np.mgrid[0:96, 0:96]
    folds = 0.5 + 0.5 * np.sin(xx / 3.2 + n * 3)
    f = 0.78 + 0.22 * n + 0.14 * folds
    out = v.copy()
    out[robe, :3] = np.clip(rgb[robe] * f[robe][:, None], 0, 255).astype(np.uint8)
    out = shade(out, mask=robe, strength=0.45)
    return quantize(out, 48)


def knochenhain_old_tiles(moss):
    """Knochenbaum (3) und Tor (4): die alte Form auf Geminis Moos, die Knochen schattiert."""
    out = []
    for t in (basis("knochenhain_baum", 32, 32), basis("knochenhain_tor", 32, 32)):
        bg = np.median(t[:, :, :3].reshape(-1, 3), axis=0)
        diff = np.abs(t[:, :, :3].astype(int) - bg).sum(2) > 40
        lum = t[:, :, :3].astype(float) @ np.array([0.2126, 0.7152, 0.0722]) / 255
        bone = diff & (lum > 0.5)
        f = moss.copy()
        other = diff & ~bone
        f[other] = t[other]
        out.append(boneify(f, bone))
    return out


def urbaum():
    old = basis("knochenhain_urbaum", 64, 96)
    lum = old[:, :, :3].astype(float) @ np.array([0.2126, 0.7152, 0.0722]) / 255
    bone = (old[:, :, 3] > 0) & (lum > 0.6) & (np.abs(old[:, :, 0].astype(int) - old[:, :, 2]) < 60)
    out = boneify(old, bone)
    return darken_edge(out)


def koeder_and_nester():
    S = "sporenwolke"
    red = sprite(S, [(328, 336, 460, 484)], 16, 16)[0]
    nest = sprite(S, [(16, 540, 288, 768)], 32, 32, anchor="center")[0]
    out = []
    for i, hue in enumerate((0.0, 0.6, 0.14)):
        k = red if i == 0 else hue_shift(red, hue)
        if i == 2:  # Gelb aus dunklem Rot wird oliv; aufhellen, ohne den Rand anzutasten
            lit = (k[:, :, 3] > 0) & (k[:, :, :3].sum(2) > 120)
            k = k.copy()
            k[lit, :3] = np.clip(k[lit, :3].astype(float) * 1.5 + 20, 0, 255).astype(np.uint8)
        out.append((f"sporenwolke/koeder_{i}", [k]))
        out.append((f"sporenwolke/nest_{i}", [hue_shift(nest, hue)]))
    return out


def parlament_tiles():
    """Geminis Dielen aus dem Kabinett, wärmer und heller (Rindenbretter der Baumkrone), das Nest
    ist Geminis Erdnest aus der Sporenwolke auf diesen Brettern."""
    K = "kabinett"
    # Nur die waagerechten Dielen (Bild 1 gespiegelt); quer und längs im Wechsel ergab ein Schachbrett.
    t = tile(K, (1256, 160, 1560, 556))
    # Geminis Diele hat einen Lichtverlauf, der sich gekachelt zum Rautenmuster wiederholt: glätten.
    rgb = t[:, :, :3].astype(float)
    low = np.array(Image.fromarray(t[:, :, :3]).resize((2, 2), Image.BOX).resize((32, 32), Image.BILINEAR)).astype(float)
    rgb = rgb / np.maximum(low, 1) * low.mean(axis=(0, 1))
    t[:, :, :3] = np.clip(rgb * [1.35, 1.2, 1.0] + 6, 0, 255).astype(np.uint8)
    planks = [t, np.ascontiguousarray(t[:, ::-1])]
    nest = sprite("sporenwolke", [(396, 616, 620, 764)], 30, 30, anchor="center")[0]
    n = planks[0].copy()
    m = nest[:, :, 3] > 0
    n[1:31, 1:31][m] = nest[m]
    return [("parlament/tiles", planks + [n])]


WORLDS = [meridian, inverse_meridian, kippfels, rostgarten, kabinett, meer, amboss, sporenwolke, frequenz,
          knochenhain, parlament, glaszeit, archiv]


def build(only=None):
    groups = []
    for w in WORLDS:
        if only is None or w.__name__ in only:
            groups += w()
    return groups


if __name__ == "__main__":
    only = os.environ.get("NUR_WELT")
    groups = build(only.split(",") if only else None)
    small = [f for g in groups for f in g[1] if f.shape[1] <= 128]
    rows = [small[i:i + 16] for i in range(0, len(small), 16)]
    sheet(os.path.join(HERE, "../gemini_vorschau.png"), rows, 3)
    for g in groups:
        if g[1][0].shape[1] == 640:
            Image.fromarray(g[1][0]).save(os.path.join(HERE, f"../gemini_{g[0].replace('/', '_')}.png"))
    if os.environ.get("NUR_VORSCHAU") != "1":
        save_all(groups)
