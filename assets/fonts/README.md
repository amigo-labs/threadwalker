# Spielschrift

`threadwalker_pixel.ttf` ist die 5×7-Pixelschrift der Engine (AmigoPixel, 95 ASCII-Zeichen) plus
14 Zeichen, die das Spiel braucht: ä ö ü Ä Ö Ü ß – — „ “ ” … ×. Das Spiel lädt sie beim Start und
setzt sie als Standardschrift (`Threadwalker::init`).

Neu bauen oder erweitern: `erweitern.py` (braucht fontTools) mit der Engine-Schrift als Quelle.
Neue Zeichen dort als 5×7-Raster eintragen. Der Test
`default_font_has_a_glyph_for_every_character_in_texts_and_data` schlägt fehl, sobald ein Text ein
Zeichen ohne Glyphe enthält.
