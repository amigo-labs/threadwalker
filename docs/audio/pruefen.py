#!/usr/bin/env python3
"""Prüft gelieferte Audiodateien unter assets/audio/ gegen manifest.tsv.

Aufruf (aus dem Repo-Wurzelverzeichnis oder von hier):
  python3 docs/audio/pruefen.py                    # alles, fehlende Dateien sind Fehler
  python3 docs/audio/pruefen.py --nur-vorhandene   # fehlende Dateien nur zählen
  python3 docs/audio/pruefen.py music/amboss.ogg   # einzelne Dateien (Pfad relativ zu assets/audio/)
  python3 docs/audio/pruefen.py --wurzel /pfad/zu/audio

Geprüft wird je Datei:
  - Format: OGG Vorbis (Musik, Ambience, Stimme) bzw. WAV 16 Bit (SFX), 44,1 kHz, Kanalzahl
  - Dateiname: Kleinbuchstaben, Ziffern, Unterstrich, keine Umlaute
  - Spitzenpegel höchstens -1 dBFS
  - Lautheit: Musik -14 LUFS, Ambience -24 LUFS (Fehler ab 2 LU Abweichung)
  - SFX: keine Stille am Anfang (Ton spätestens nach 5 ms)
  - Loops (Ambience, Musik mit Loop-Takten, *_loop.wav): kein Sprung an der Nahtstelle, kein Ausblenden
  - Loop-Musik: Länge = Takte × Schläge × 60 / BPM (Warnung)
  - Rhythmus-Stücke (Spalte streng): Länge auf 5 ms genau, erster Schlag bei 0, Tempo aus dem
    Signal geschätzt, Schläge liegen auf dem Raster

Braucht ffmpeg/ffprobe und numpy. Rückgabewert 1, sobald ein Fehler auftritt.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

import numpy as np

HIER = Path(__file__).resolve().parent
STANDARD_WURZEL = HIER.parent.parent / "assets" / "audio"
SR = 44100
ZIEL_LUFS = {"musik": -14.0, "ambience": -24.0}
STEM = re.compile(r"^music/(frequenz_1|frequenz_2|frequenz_3_static)_(drums|bass|pads|lead)\.ogg$")


class Ergebnis:
    def __init__(self, pfad):
        self.pfad = pfad
        self.fehler = []
        self.warnungen = []
        self.infos = []

    def f(self, text):
        self.fehler.append(text)

    def w(self, text):
        self.warnungen.append(text)

    def i(self, text):
        self.infos.append(text)


def lade_manifest():
    eintraege = {}
    for zeile in (HIER / "manifest.tsv").read_text(encoding="utf-8").splitlines():
        if not zeile or zeile.startswith("#"):
            continue
        pfad, typ, kanaele, bpm, takt, loop_takte, streng = zeile.split("\t")
        eintraege[pfad] = {
            "typ": typ,
            "kanaele": int(kanaele),
            "bpm": None if bpm == "-" else float(bpm),
            "takt": None if takt == "-" else int(takt),
            "loop_takte": None if loop_takte == "-" else int(loop_takte),
            "streng": streng == "ja",
        }
    return eintraege


def stem_eintrag(pfad, manifest):
    m = STEM.match(pfad)
    if not m:
        return None
    haupt = dict(manifest[f"music/{m.group(1)}.ogg"])
    return haupt


def ffprobe(datei):
    aus = subprocess.run(
        ["ffprobe", "-v", "error", "-show_streams", "-show_format", "-of", "json", str(datei)],
        capture_output=True, text=True,
    )
    if aus.returncode != 0:
        return None
    daten = json.loads(aus.stdout)
    streams = [s for s in daten.get("streams", []) if s.get("codec_type") == "audio"]
    return (streams[0] if streams else None), daten.get("format", {})


def dekodieren(datei, kanaele):
    aus = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(datei), "-f", "f32le", "-acodec", "pcm_f32le",
         "-ar", str(SR), "-ac", str(kanaele), "-"],
        capture_output=True,
    )
    if aus.returncode != 0:
        return None
    x = np.frombuffer(aus.stdout, dtype="<f4")
    return x.reshape(-1, kanaele)


def lautheit(datei):
    aus = subprocess.run(
        ["ffmpeg", "-v", "info", "-nostats", "-i", str(datei), "-af", "ebur128", "-f", "null", "-"],
        capture_output=True, text=True,
    )
    treffer = re.findall(r"I:\s+(-?[\d.]+|-inf) LUFS", aus.stderr)
    if not treffer or treffer[-1] == "-inf":
        return None
    return float(treffer[-1])


def db(x):
    return 20 * np.log10(max(x, 1e-12))


def onset_huelle(mono, hop=256, fenster=1024, bis_hz=None):
    """Spektraler Fluss: wie stark nimmt die Energie je Frame zu.

    Mit bis_hz nur das Band darunter (Kick und Bass markieren die Eins; Hi-Hats würden sie im
    Gesamtspektrum überdecken). Vorne wird ein Fenster Stille angehängt, damit auch ein Schlag genau bei 0 s als Anstieg
    erscheint. Rückgabe: Hülle, Hop und die Zeit (s), die Frame 0 entspricht (Fenstermitte).
    """
    mono = np.concatenate([np.zeros(fenster), mono])
    n = 1 + (len(mono) - fenster) // hop
    if n < 4:
        return np.zeros(1), hop, 0.0
    idx = np.arange(fenster)[None, :] + hop * np.arange(n)[:, None]
    frames = mono[idx] * np.hanning(fenster)
    spek = np.log1p(np.abs(np.fft.rfft(frames, axis=1)) * 10)
    if bis_hz is not None:
        spek = spek[:, 1: max(2, int(bis_hz * fenster / SR) + 1)]
    fluss = np.concatenate([[0.0], np.maximum(0, np.diff(spek, axis=0)).sum(axis=1)])
    fluss -= np.convolve(fluss, np.ones(16) / 16, mode="same")  # langsamen Anteil abziehen
    t0 = (fenster / 2 - fenster) / SR
    return np.maximum(fluss, 0), hop, t0


def tempo_schaetzen(huelle, hop, bpm_min=60, bpm_max=200):
    h = huelle - huelle.mean()
    ak = np.fft.irfft(np.abs(np.fft.rfft(h, 2 * len(h))) ** 2)[: len(h)]
    fps = SR / hop
    lags = np.arange(int(fps * 60 / bpm_max), int(fps * 60 / bpm_min) + 1)
    lags = lags[lags < len(ak)]
    if len(lags) == 0:
        return None
    besser = lags[np.argmax(ak[lags])]
    # parabolische Verfeinerung
    if 0 < besser < len(ak) - 1:
        a, b, c = ak[besser - 1], ak[besser], ak[besser + 1]
        verschiebung = 0.5 * (a - c) / (a - 2 * b + c) if (a - 2 * b + c) != 0 else 0
    else:
        verschiebung = 0
    return 60 * fps / (besser + verschiebung)


def pruefe_rhythmus(e, x, eintrag):
    bpm, takt, takte = eintrag["bpm"], eintrag["takt"], eintrag["loop_takte"]
    soll = takte * takt * 60 / bpm
    ist = len(x) / SR
    if abs(ist - soll) > 0.005:
        e.f(f"Länge {ist:.3f} s, nötig {soll:.3f} s ({takte} Takte bei {bpm:g} BPM)")
    mono = x.mean(axis=1)
    huelle, hop, t0 = onset_huelle(mono)
    if huelle.max() <= 0:
        e.f("kein Beat erkennbar")
        return
    fps = SR / hop
    zeiten = t0 + np.arange(len(huelle)) / fps
    bass, _, _ = onset_huelle(mono, bis_hz=250)
    erster = zeiten[np.argmax(bass > 0.3 * bass.max())] if bass.max() > 0 else 0.0
    if erster > 0.025:
        e.f(f"erster Schlag erst bei {erster * 1000:.0f} ms (muss auf 0 liegen, kein Auftakt)")
    geschaetzt = tempo_schaetzen(huelle, hop)
    if geschaetzt is not None:
        # Halbe/doppelte Tempi zählen als dasselbe Raster
        kandidaten = [geschaetzt, geschaetzt * 2, geschaetzt / 2]
        naechstes = min(kandidaten, key=lambda k: abs(k - bpm))
        e.i(f"Tempo geschätzt {naechstes:.2f} BPM")
        if abs(naechstes - bpm) > 0.25:
            e.f(f"Tempo {naechstes:.2f} BPM, nötig {bpm:g}")
    # Die Hülle wird modulo Schlagdauer gefaltet: Bei festem Tempo stapeln sich die Schläge zu
    # scharfen Spitzen, bei Drift oder falschem Tempo verschmieren sie.
    schlag = 60 / bpm
    faecher = 48
    profil = phasenprofil(huelle, zeiten, schlag, faecher)
    schaerfe = profil.max() / max(profil.mean(), 1e-9)
    e.i(f"Rasterschärfe {schaerfe:.1f}")
    if schaerfe < 2.5:
        e.f(f"Schläge stapeln sich nicht auf dem {bpm:g}-BPM-Raster (Schärfe {schaerfe:.1f}, nötig ≥ 2,5): "
            "Tempo driftet oder Beat zu schwach")
    else:
        breite = max(1, int(np.ceil(0.030 / schlag * faecher)))
        bass_profil = phasenprofil(bass, zeiten, schlag, faecher)
        um_null = bass_profil[[(k % faecher) for k in range(-breite, breite + 1)]]
        if um_null.max() < 0.5 * bass_profil.max():
            e.f("auf den Rasterpunkten ab Sekunde 0 liegt kein Schlag (Raster verschoben?)")
    mitte = len(huelle) // 2
    if mitte / fps > 4 * schlag:
        p1 = phasenprofil(huelle[:mitte], zeiten[:mitte], schlag, faecher)
        p2 = phasenprofil(huelle[mitte:], zeiten[mitte:], schlag, faecher)
        a, b = p1 - p1.mean(), p2 - p2.mean()
        korr = np.fft.irfft(np.conj(np.fft.rfft(a)) * np.fft.rfft(b), faecher)
        verschiebung = int(np.argmax(korr))
        if verschiebung > faecher // 2:
            verschiebung -= faecher
        versatz = verschiebung / faecher * schlag
        if abs(versatz) > 0.015:
            e.f(f"Raster verschiebt sich zwischen erster und zweiter Hälfte um {versatz * 1000:+.0f} ms "
                "(Tempo-Drift)")


def phasenprofil(huelle, zeiten, schlag, faecher):
    """Mittlere Onset-Stärke je Phase im Schlag (Fach 0 = auf dem Schlag)."""
    phase = np.mod(zeiten / schlag, 1.0)
    fach = np.round(phase * faecher).astype(int) % faecher
    summe = np.bincount(fach, weights=huelle, minlength=faecher)
    anzahl = np.maximum(np.bincount(fach, minlength=faecher), 1)
    return summe / anzahl


def pruefe_loop(e, x):
    n = int(0.1 * SR)
    if len(x) < 4 * n:
        return
    sprung = np.abs(x[-1] - x[0]).max()
    steigung = np.abs(np.diff(x[:64], axis=0)).mean() + np.abs(np.diff(x[-64:], axis=0)).mean()
    if sprung > max(0.05, 4 * steigung):
        e.w(f"Nahtstelle springt um {sprung:.3f} (Klick beim Loopen möglich)")
    rms_gesamt = np.sqrt(np.mean(x ** 2))
    rms_ende = np.sqrt(np.mean(x[-n:] ** 2))
    rms_anfang = np.sqrt(np.mean(x[:n] ** 2))
    if rms_gesamt > 0 and db(rms_ende / rms_gesamt) < -20:
        e.w(f"Ende ist {db(rms_ende / rms_gesamt):.0f} dB leiser als der Schnitt (blendet aus?)")
    m = int(0.5 * SR)
    rms_ende, rms_anfang = np.sqrt(np.mean(x[-m:] ** 2)), np.sqrt(np.mean(x[:m] ** 2))
    if rms_anfang > 0 and rms_ende > 0 and abs(db(rms_ende / rms_anfang)) > 12:
        e.w(f"Pegel springt an der Nahtstelle um {db(rms_ende / rms_anfang):+.0f} dB")


def pruefe_datei(wurzel, pfad, eintrag):
    e = Ergebnis(pfad)
    datei = wurzel / pfad
    if not re.fullmatch(r"[a-z0-9_/]+\.(ogg|wav)", pfad):
        e.f("Dateiname: nur Kleinbuchstaben, Ziffern, Unterstrich; Endung .ogg oder .wav")
    probe = ffprobe(datei)
    if probe is None or probe[0] is None:
        e.f("keine lesbare Audiodatei")
        return e
    stream, fmt = probe
    typ = eintrag["typ"]
    codec = stream.get("codec_name")
    if typ == "sfx":
        if codec not in ("pcm_s16le",):
            e.f(f"Format {codec}, nötig WAV 16 Bit (pcm_s16le)")
    elif codec != "vorbis":
        e.f(f"Format {codec}, nötig OGG Vorbis")
    if int(stream.get("sample_rate", 0)) != SR:
        e.f(f"Abtastrate {stream.get('sample_rate')} Hz, nötig {SR}")
    kanaele = int(stream.get("channels", 0))
    if kanaele != eintrag["kanaele"]:
        art = "Stereo" if eintrag["kanaele"] == 2 else "Mono"
        e.f(f"{kanaele} Kanäle, nötig {art}")

    x = dekodieren(datei, max(1, kanaele))
    if x is None or len(x) == 0:
        e.f("lässt sich nicht dekodieren")
        return e
    e.i(f"{len(x) / SR:.2f} s")

    spitze = db(np.abs(x).max())
    if spitze > -0.9:
        e.f(f"Spitzenpegel {spitze:.1f} dBFS, höchstens -1")

    if typ in ZIEL_LUFS:
        lufs = lautheit(datei)
        if lufs is None:
            e.f("Lautheit nicht messbar (stumm?)")
        else:
            e.i(f"{lufs:.1f} LUFS")
            abw = lufs - ZIEL_LUFS[typ]
            if abs(abw) > 2:
                e.f(f"Lautheit {lufs:.1f} LUFS, Ziel {ZIEL_LUFS[typ]:g} (±2)")
            elif abs(abw) > 1:
                e.w(f"Lautheit {lufs:.1f} LUFS, Ziel {ZIEL_LUFS[typ]:g}")

    if typ == "sfx":
        schwelle = 10 ** (-40 / 20)
        laut = np.nonzero(np.abs(x).max(axis=1) > schwelle)[0]
        if len(laut) == 0:
            e.f("stumm")
        elif laut[0] / SR > 0.005:
            e.f(f"{laut[0] / SR * 1000:.0f} ms Stille am Anfang (höchstens 5)")

    name = pfad.rsplit("/", 1)[-1]
    ist_loop = typ == "ambience" or eintrag["loop_takte"] is not None or "_loop" in name
    if ist_loop:
        pruefe_loop(e, x)
    if typ == "ambience" and not 30 <= len(x) / SR <= 60:
        e.w(f"Ambience {len(x) / SR:.1f} s lang, gedacht 30–60 s")

    if eintrag["streng"]:
        pruefe_rhythmus(e, x, eintrag)
    elif eintrag["loop_takte"] and eintrag["bpm"]:
        soll = eintrag["loop_takte"] * eintrag["takt"] * 60 / eintrag["bpm"]
        if abs(len(x) / SR - soll) > 0.05:
            e.w(f"Länge {len(x) / SR:.2f} s, für {eintrag['loop_takte']} Takte bei "
                f"{eintrag['bpm']:g} BPM wären es {soll:.2f} s (Überblenden passt dann nicht)")
    return e


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("dateien", nargs="*", help="Pfade relativ zur Wurzel (Standard: alle)")
    ap.add_argument("--wurzel", type=Path, default=STANDARD_WURZEL)
    ap.add_argument("--nur-vorhandene", action="store_true", help="fehlende Dateien sind kein Fehler")
    ap.add_argument("--leise", action="store_true", help="nur Dateien mit Fehlern oder Warnungen zeigen")
    args = ap.parse_args()

    manifest = lade_manifest()
    wurzel = args.wurzel.resolve()
    vorhanden = sorted(
        str(p.relative_to(wurzel)).replace("\\", "/")
        for p in wurzel.rglob("*") if p.is_file()
    ) if wurzel.is_dir() else []

    if args.dateien:
        zu_pruefen = args.dateien
        fehlend = [p for p in zu_pruefen if p not in vorhanden]
    else:
        zu_pruefen = [p for p in vorhanden]
        fehlend = [p for p in manifest if p not in vorhanden]

    fehler = warnungen = ok = 0
    for pfad in zu_pruefen:
        if pfad in fehlend:
            continue
        eintrag = manifest.get(pfad) or stem_eintrag(pfad, manifest)
        if eintrag is None:
            print(f"WARNUNG  {pfad}: steht nicht im Manifest (Tippfehler im Namen?)")
            warnungen += 1
            continue
        e = pruefe_datei(wurzel, pfad, eintrag)
        info = f" ({', '.join(e.infos)})" if e.infos else ""
        if e.fehler:
            fehler += 1
            print(f"FEHLER   {pfad}{info}")
        elif e.warnungen:
            warnungen += 1
            print(f"WARNUNG  {pfad}{info}")
        else:
            ok += 1
            if not args.leise:
                print(f"OK       {pfad}{info}")
        for t in e.fehler:
            print(f"           ✗ {t}")
        for t in e.warnungen:
            print(f"           ! {t}")

    if fehlend:
        if args.nur_vorhandene:
            print(f"\n{len(fehlend)} Dateien aus dem Manifest fehlen noch.")
        else:
            print(f"\nFEHLEND ({len(fehlend)}):")
            for p in fehlend:
                print(f"  {p}")
    gefehlt = 0 if args.nur_vorhandene else len(fehlend)
    print(f"\n{ok} ok, {warnungen} mit Warnung, {fehler} mit Fehler, {gefehlt} fehlend "
          f"(Manifest: {len(manifest)} Dateien, Wurzel: {wurzel})")
    return 1 if (fehler or gefehlt) else 0


if __name__ == "__main__":
    sys.exit(main())
