#!/usr/bin/env python3
"""Baut threadwalker_pixel.ttf: die 5×7-Pixelschrift der Engine (AmigoPixel)
plus die Zeichen, die das Spiel braucht und die ihr fehlen.

Aufruf: python3 erweitern.py <pfad/zu/amigo_pixel.ttf> threadwalker_pixel.ttf
Braucht fontTools (pip install fonttools).

Jede Glyphe ist ein 5×7-Raster, ein 100×100-Quadrat je Pixel, Vorschub 600.
"""
import sys
from fontTools.pens.recordingPen import RecordingPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

PX, COLS, ROWS, ADVANCE = 100, 5, 7, 600


def bitmap(font, ch):
    """Raster einer vorhandenen Glyphe, Zeile 0 oben."""
    pen = RecordingPen()
    font.getGlyphSet()[font.getBestCmap()[ord(ch)]].draw(pen)
    grid = [[False] * COLS for _ in range(ROWS)]
    for op, args in pen.value:
        if op == "moveTo":
            x, y = args[0]
            grid[ROWS - 1 - y // PX][x // PX] = True
    return grid


def rows(text):
    return [[c == "#" for c in line] for line in text.strip().split("\n")]


def with_dots(lower):
    """Kleinbuchstabe (untere fünf Zeilen) mit zwei Punkten in der obersten."""
    g = [r[:] for r in lower]
    assert not any(g[0]) and not any(g[1]), "kein Platz für Punkte"
    g[0][1] = g[0][3] = True
    return g


def capital_with_dots(upper):
    """Großbuchstabe auf fünf Zeilen gestaucht, darüber zwei Punkte."""
    small = [upper[i] for i in (0, 1, 3, 4, 6)]
    return [[False, True, False, True, False], [False] * COLS] + [r[:] for r in small]


def glyph(grid):
    pen = TTGlyphPen(None)
    for r, line in enumerate(grid):
        for c, on in enumerate(line):
            if on:
                x, y = c * PX, (ROWS - 1 - r) * PX
                pen.moveTo((x, y))
                pen.lineTo((x + PX, y))
                pen.lineTo((x + PX, y + PX))
                pen.lineTo((x, y + PX))
                pen.closePath()
    return pen.glyph()


def main(src, dst):
    font = TTFont(src)
    new = {
        "ä": with_dots(bitmap(font, "a")),
        "ö": with_dots(bitmap(font, "o")),
        "ü": with_dots(bitmap(font, "u")),
        "Ä": capital_with_dots(bitmap(font, "A")),
        "Ö": capital_with_dots(bitmap(font, "O")),
        "Ü": capital_with_dots(bitmap(font, "U")),
        "ß": rows(".###.\n#...#\n#..#.\n#.##.\n#...#\n#...#\n#.##."),
        "–": rows(".....\n.....\n.....\n.###.\n.....\n.....\n....."),
        "—": rows(".....\n.....\n.....\n#####\n.....\n.....\n....."),
        "„": rows(".....\n.....\n.....\n.....\n.....\n.#.#.\n#.#.."),
        "“": rows(".#.#.\n#.#..\n.....\n.....\n.....\n.....\n....."),
        "”": rows(".#.#.\n#.#..\n.....\n.....\n.....\n.....\n....."),
        "…": rows(".....\n.....\n.....\n.....\n.....\n.....\n#.#.#"),
        "×": rows(".....\n.....\n.#.#.\n..#..\n.#.#.\n.....\n....."),
    }
    order = font.getGlyphOrder()
    for ch, grid in new.items():
        assert len(grid) == ROWS and all(len(r) == COLS for r in grid), ch
        name = "uni%04X" % ord(ch)
        font["glyf"][name] = glyph(grid)
        font["hmtx"][name] = (ADVANCE, 0)
        if name not in order:  # glyf hängt den Namen teils selbst an
            order.append(name)
        for table in font["cmap"].tables:
            if table.isUnicode():
                table.cmap[ord(ch)] = name
    font.setGlyphOrder(order)
    font["glyf"].setGlyphOrder(order)
    for record in font["name"].names:
        if record.nameID in (1, 4, 6):
            record.string = "ThreadwalkerPixel"
    font.save(dst)
    print(len(font.getBestCmap()), "Zeichen in", dst)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
