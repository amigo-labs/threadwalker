"""Gemeinsame Helfer der Sprite-Generatoren: Leinwand, Schattierung, Umriss, Rauschen, Speichern.

Alle Funktionen arbeiten auf numpy-Arrays (Höhe x Breite x 4, uint8, RGBA). Zufall nur über
`rng(seed)`, damit ein erneuter Lauf dieselben Pixel ergibt (Spec sprites-glaszeit-archiv AC-05).
"""
import os
import numpy as np
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
SPRITES = os.path.normpath(os.path.join(HERE, "../../../assets/sprites"))
PINCEL = os.environ.get("PINCEL_MCP", "/home/user/amigo-labs/amigo-pincel/target/release/pincel-mcp")

OUTLINE = (18, 12, 26, 255)


def rng(seed):
    return np.random.default_rng(seed)


def canvas(w, h, colour=(0, 0, 0, 0)):
    a = np.zeros((h, w, 4), np.uint8)
    a[:, :] = colour
    return a


def draw(a):
    """PIL-Zeichenfläche auf einer Kopie; `done()` liefert das Array zurück."""
    im = Image.fromarray(a, "RGBA")
    d = ImageDraw.Draw(im)
    d.done = lambda: np.asarray(im).copy()
    return d


def mix(c1, c2, t):
    return tuple(int(round(c1[i] + (c2[i] - c1[i]) * t)) for i in range(3)) + (255,)


def tone(c, f):
    """Heller (f > 1) oder dunkler (f < 1); behält Alpha 255."""
    return tuple(max(0, min(255, int(c[i] * f))) for i in range(3)) + (255,)


def value_noise(w, h, cell, seed):
    """Weiches Rauschen 0..1 aus einem groben Zufallsgitter (bilinear), kachelbar."""
    r = rng(seed)
    gw, gh = w // cell, h // cell
    grid = r.random((gh, gw))
    out = np.zeros((h, w))
    for y in range(h):
        for x in range(w):
            fx, fy = x / cell, y / cell
            x0, y0 = int(fx) % gw, int(fy) % gh
            x1, y1 = (x0 + 1) % gw, (y0 + 1) % gh
            tx, ty = fx - int(fx), fy - int(fy)
            tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
            a = grid[y0, x0] * (1 - tx) + grid[y0, x1] * tx
            b = grid[y1, x0] * (1 - tx) + grid[y1, x1] * tx
            out[y, x] = a * (1 - ty) + b * ty
    return out


def ramp(a, mask, colours, values):
    """Färbt die Pixel unter `mask` mit `colours` nach `values` (0..1) in festen Stufen."""
    n = len(colours)
    idx = np.clip((values * n).astype(int), 0, n - 1)
    for i, c in enumerate(colours):
        sel = mask & (idx == i)
        a[sel] = c
    return a


def opaque(a, limit=200):
    return a[:, :, 3] >= limit


def shade(a, mask=None, light=(-0.6, -0.8), strength=0.45, steps=4):
    """Lichtverlauf von oben links über die deckenden Pixel, in `steps` Stufen."""
    m = opaque(a) if mask is None else mask
    ys, xs = np.nonzero(m)
    if len(xs) == 0:
        return a
    x0, x1, y0, y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
    gx = (np.arange(a.shape[1]) - x0) / max(1, x1 - x0) - 0.5
    gy = (np.arange(a.shape[0]) - y0) / max(1, y1 - y0) - 0.5
    v = -(light[0] * gx[None, :] + light[1] * gy[:, None])  # -0.7..0.7
    v = np.round((v + 0.7) / 1.4 * (steps - 1)) / (steps - 1)  # 0..1 gestuft
    f = 1 - strength / 2 + strength * v
    out = a.copy()
    for c in range(3):
        ch = out[:, :, c].astype(float)
        ch[m] = np.clip(ch[m] * f[m], 0, 255)
        out[:, :, c] = ch.astype(np.uint8)
    return out


def rim_light(a, colour, mask=None):
    """Helle Kante oben links: deckende Pixel, deren Nachbar oben oder links frei ist."""
    m = opaque(a) if mask is None else mask
    up = np.zeros_like(m)
    up[1:, :] = m[:-1, :]
    left = np.zeros_like(m)
    left[:, 1:] = m[:, :-1]
    edge = m & (~up | ~left)
    out = a.copy()
    out[edge] = colour
    return out


def outline(a, colour=OUTLINE):
    """Dunkler Umriss: jedes freie Pixel neben einem deckenden wird Umrissfarbe."""
    m = opaque(a, 1)
    n = np.zeros_like(m)
    n[1:, :] |= m[:-1, :]
    n[:-1, :] |= m[1:, :]
    n[:, 1:] |= m[:, :-1]
    n[:, :-1] |= m[:, 1:]
    out = a.copy()
    out[n & ~m] = colour
    return out


def darken_edge(a, colour=OUTLINE):
    """Macht die äußersten deckenden Pixel dunkel (Umriss innerhalb der Form)."""
    m = opaque(a)
    full = np.ones_like(m)
    inner = m.copy()
    inner[1:, :] &= m[:-1, :]
    inner[:-1, :] &= m[1:, :]
    inner[:, 1:] &= m[:, :-1]
    inner[:, :-1] &= m[:, 1:]
    out = a.copy()
    out[m & ~inner] = colour
    del full
    return out


def glow(a, cx, cy, radius, colour, strength=150):
    """Weicher Schein (halbtransparent) um einen Punkt, nur auf freien Pixeln."""
    out = a.copy()
    h, w = a.shape[:2]
    for y in range(h):
        for x in range(w):
            d = ((x - cx) ** 2 + (y - cy) ** 2) ** 0.5
            if d < radius and out[y, x, 3] == 0:
                al = int(strength * (1 - d / radius) ** 2)
                if al > 8:
                    out[y, x] = colour[:3] + (min(al, 190),)
    return out


def paste(dst, src, x, y):
    """Legt `src` mit Alpha auf `dst` (Pixel mit Alpha 0 bleiben frei)."""
    h, w = src.shape[:2]
    for yy in range(h):
        for xx in range(w):
            if 0 <= y + yy < dst.shape[0] and 0 <= x + xx < dst.shape[1] and src[yy, xx, 3] > 0:
                dst[y + yy, x + xx] = src[yy, xx]
    return dst


class Writer:
    """Schreibt `.aseprite`-Dateien über den MCP-Server von amigo-pincel."""

    def __init__(self):
        from mcp import Mcp
        self.m = Mcp(PINCEL, SPRITES)

    def save(self, name, frames, tags=()):
        """`tags`: Animationen als (Name, erstes Bild, letztes Bild)."""
        h, w = frames[0].shape[:2]
        self.m.tool("doc.new", mode="pixel", width=w, height=h)
        for i, f in enumerate(frames):
            if i > 0:
                self.m.tool("frame.add", duration_ms=100)
            px = [{"x": int(x), "y": int(y), "color": "#%02x%02x%02x%02x" % tuple(int(c) for c in f[y, x])}
                  for y in range(h) for x in range(w) if f[y, x, 3] > 0]
            for j in range(0, len(px), 4000):
                self.m.tool("draw.pixels", frame=i, pixels=px[j:j + 4000])
        for tag, first, last in tags:
            self.m.tool("tag.add", name=tag, **{"from": first, "to": last})
        os.makedirs(os.path.join(SPRITES, os.path.dirname(name)), exist_ok=True)
        self.m.tool("doc.save", path=name + ".aseprite")
        self.m.tool("doc.close")
        print(f"{name}: {w}x{h}, {len(frames)} Bild(er)")

    def close(self):
        self.m.close()


def sheet(path, rows, scale=4, bg=(24, 22, 30, 255)):
    """Vorschaubild: `rows` ist eine Liste von Listen von Arrays."""
    pad = 4
    w = max(sum(f.shape[1] + pad for f in row) for row in rows) + pad
    h = sum(max(f.shape[0] for f in row) + pad for row in rows) + pad
    im = Image.new("RGBA", (w, h), bg)
    y = pad
    for row in rows:
        x = pad
        for f in row:
            im.alpha_composite(Image.fromarray(f, "RGBA"), (x, y))
            x += f.shape[1] + pad
        y += max(f.shape[0] for f in row) + pad
    im.resize((w * scale, h * scale), Image.NEAREST).save(path)


def noise_fast(w, h, cell, seed):
    """Wie `value_noise`, aber vektorisiert (für große Bilder wie Hintergründe)."""
    r = rng(seed)
    gw, gh = max(1, w // cell), max(1, h // cell)
    grid = r.random((gh + 1, gw + 1))
    grid[-1, :] = grid[0, :]
    grid[:, -1] = grid[:, 0]
    fx = np.arange(w) / cell
    fy = np.arange(h) / cell
    x0 = np.floor(fx).astype(int) % gw
    y0 = np.floor(fy).astype(int) % gh
    tx = fx - np.floor(fx)
    ty = fy - np.floor(fy)
    tx = tx * tx * (3 - 2 * tx)
    ty = ty * ty * (3 - 2 * ty)
    a = grid[y0[:, None], x0[None, :]]
    b = grid[y0[:, None], x0[None, :] + 1]
    c = grid[y0[:, None] + 1, x0[None, :]]
    d = grid[y0[:, None] + 1, x0[None, :] + 1]
    top = a * (1 - tx[None, :]) + b * tx[None, :]
    bot = c * (1 - tx[None, :]) + d * tx[None, :]
    return top * (1 - ty[:, None]) + bot * ty[:, None]


def save_all(groups):
    """Schreibt mehrere Sprites in einem Lauf: Liste von (Name, [Bilder])."""
    w = Writer()
    for name, frames, *tags in groups:
        w.save(name, frames, tags[0] if tags else ())
    w.close()


def read_frames(name):
    """Liest die Bilder einer vorhandenen `.aseprite`-Datei (für Bilder, die ein Generator unverändert
    übernimmt)."""
    import json
    import shutil
    from PIL import Image
    from mcp import Mcp
    m = Mcp(PINCEL, SPRITES)
    tmp = "_lesen"
    try:
        d = json.loads(m.tool("doc.open", path=name + ".aseprite")["content"][0]["text"])
        out = []
        for i in range(d["frames"]):
            p = f"{tmp}/{i}.png"
            m.tool("export.png", doc=d["doc"], frame=i, path=p)
            out.append(np.array(Image.open(os.path.join(SPRITES, p)).convert("RGBA")))
        return out
    finally:
        m.close()
        shutil.rmtree(os.path.join(SPRITES, tmp), ignore_errors=True)
