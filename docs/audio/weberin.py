#!/usr/bin/env python3
"""Die Weberin-Melodie als Vorlage: MIDI und gerenderte Skizzen.

Erzeugt neben diesem Skript:
  weberin.mid              zwei Spuren (Melodie, Akkorde), 70 BPM, 4/4
  weberin_melodie.wav/.mp3 nur die Melodie auf einer gezupften Kupfer-Saite
  weberin_skizze.wav/.mp3  Melodie, Pad und Bandrauschen, nahtloser 8-Takt-Loop

Die WAV-Dateien bleiben lokal (.gitignore); eingecheckt sind die MP3s, die sich in
Musik-Werkzeuge hochladen lassen. Für die MP3s braucht es ffmpeg.

Tonfolge und Akkorde nach Gemini (siehe README.md). Nur numpy, feste Zufallszahlen:
jeder Lauf erzeugt dieselben Dateien.
"""

import shutil
import struct
import subprocess
import wave
from pathlib import Path

import numpy as np

HIER = Path(__file__).resolve().parent
SR = 44100
BPM = 70
BEAT = 60.0 / BPM
TAKTE = 8
LAENGE = int(round(TAKTE * 4 * BEAT * SR))

# (MIDI-Note, Dauer in Vierteln), Takt für Takt
MELODIE = [
    [(62, 1), (71, 1), (69, 1), (67, 1)],  # 1  G      d' h' a' g'
    [(64, 1), (67, 1), (69, 1), (71, 1)],  # 2  e      e' g' a' h'
    [(72, 1), (71, 1), (69, 1), (67, 1)],  # 3  C  D   c'' h' a' g'
    [(69, 4)],                             # 4  Dsus4 D  a'
    [(62, 1), (71, 1), (69, 1), (67, 1)],  # 5  G      d' h' a' g'
    [(66, 1), (67, 1), (69, 1), (71, 1)],  # 6  H7 e   fis' g' a' h'
    [(72, 1), (75, 1), (74, 1), (70, 1)],  # 7  c      c'' es'' d'' b'
    [(69, 2), (67, 2)],                    # 8  D7 G   a' g'
]

# je Takt zwei Akkorde (halbe Takte), Bass zuerst
G = [43, 55, 59, 62]
EM = [40, 55, 59, 64]
C = [36, 55, 60, 64]
D = [38, 54, 57, 62]
DSUS4 = [38, 55, 57, 62]
H7 = [35, 54, 57, 63]
CM = [36, 55, 60, 63]
D7 = [38, 54, 60, 62]
AKKORDE = [(G, G), (EM, EM), (C, D), (DSUS4, D), (G, G), (H7, EM), (CM, CM), (D7, G)]


def hz(note):
    return 440.0 * 2 ** ((note - 69) / 12)


def zupfen(note, dauer, rng):
    """Karplus-Strong: gezupfte Saite mit leicht metallischem Oberton."""
    n = int(dauer * SR)
    periode = max(2, int(round(SR / hz(note))))
    puffer = rng.uniform(-1, 1, periode)
    # weicher Anschlag: Rauschen einmal glätten
    puffer = 0.5 * (puffer + np.roll(puffer, 1))
    out = np.zeros(n + periode + 1)
    out[1:periode + 1] = puffer
    abklingen = 0.996
    # y[i] = d * (y[i-p] + y[i-p-1]) / 2, blockweise je eine Periode
    i = periode + 1
    while i < len(out):
        stueck = min(periode, len(out) - i)
        a = out[i - periode:i - periode + stueck]
        b = out[i - periode - 1:i - periode - 1 + stueck]
        out[i:i + stueck] = abklingen * 0.5 * (a + b)
        i += stueck
    out = out[1:]
    ton = out[periode:]
    # Kupfer: ein leiser, schnell verklingender Oberton eine Duodezime höher
    t = np.arange(n) / SR
    ton = ton + 0.12 * np.sin(2 * np.pi * hz(note) * 3 * t) * np.exp(-t * 6)
    ausklang = np.minimum(1.0, np.linspace(dauer, 0, n) / 0.05)  # 50 ms Ausblenden am Ende
    return ton * ausklang


def pad(akkord, dauer):
    """Warmes Pad: wenige Obertöne, langsamer Ein- und Ausklang."""
    n = int(dauer * SR)
    t = np.arange(n) / SR
    ton = np.zeros(n)
    for k, note in enumerate(akkord):
        f = hz(note)
        gewicht = 1.3 if k == 0 else 1.0
        for h, a in ((1, 1.0), (2, 0.25), (3, 0.08)):
            ton += gewicht * a * np.sin(2 * np.pi * f * h * t + k)
    huelle = np.minimum(1.0, t / 0.35) * np.minimum(1.0, (dauer - t) / 0.35)
    return ton * huelle / len(akkord)


def hall(signal, sekunden=1.8, anteil=0.3, rng=None):
    """Kreisfaltung mit abklingendem Rauschen: der Hall läuft ins Loop-Anfangsstück über."""
    n = len(signal)
    t = np.arange(n) / SR
    ir = rng.normal(0, 1, n) * np.exp(-t * 6.9 / sekunden)
    ir[: int(0.012 * SR)] = 0  # kurze Vorverzögerung
    ir /= np.sqrt(np.sum(ir ** 2))
    nass = np.fft.irfft(np.fft.rfft(signal) * np.fft.rfft(ir), n)
    return (1 - anteil) * signal + anteil * nass


def legen(ziel, klang, start):
    """Klang ab start in den Loop legen; was hinten übersteht, kommt vorne wieder an."""
    for i in range(0, len(klang), len(ziel)):
        teil = klang[i:i + len(ziel)]
        s = (start + i) % len(ziel)
        ende = min(len(ziel), s + len(teil))
        ziel[s:ende] += teil[: ende - s]
        ziel[: len(teil) - (ende - s)] += teil[ende - s:]


def melodiespur(rng):
    spur = np.zeros(LAENGE)
    pos = 0.0
    for takt in MELODIE:
        for note, viertel in takt:
            dauer = viertel * BEAT
            klang = zupfen(note, dauer + 1.2, rng) * 0.55
            legen(spur, klang, int(round(pos * SR)))
            pos += dauer
    return spur


def padspur():
    spur = np.zeros(LAENGE)
    halb = 2 * BEAT
    for t, (a, b) in enumerate(AKKORDE):
        for j, akkord in enumerate((a, b)):
            start = (t * 2 + j) * halb
            legen(spur, pad(akkord, halb + 0.35) * 0.18, int(round(start * SR)))
    return spur


def normalisieren(x, spitze_db=-1.0):
    return x / np.max(np.abs(x)) * 10 ** (spitze_db / 20)


def schreibe_wav(pfad, links, rechts):
    daten = np.stack([links, rechts], axis=1)
    pcm = np.clip(np.round(daten * 32767), -32768, 32767).astype("<i2")
    with wave.open(str(pfad), "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(pcm.tobytes())


def vlq(wert):
    out = [wert & 0x7F]
    wert >>= 7
    while wert:
        out.append((wert & 0x7F) | 0x80)
        wert >>= 7
    return bytes(reversed(out))


def spur_bytes(ereignisse, name):
    """ereignisse: (tick, bytes); erzeugt einen MTrk-Block."""
    daten = b"\x00\xff\x03" + vlq(len(name)) + name.encode()
    letzter = 0
    for tick, ev in sorted(ereignisse, key=lambda e: (e[0], e[1][0] & 0xF0 != 0x80)):
        daten += vlq(tick - letzter) + ev
        letzter = tick
    daten += b"\x00\xff\x2f\x00"
    return b"MTrk" + struct.pack(">I", len(daten)) + daten


def schreibe_midi(pfad):
    tpq = 480
    tempo = int(round(60_000_000 / BPM))
    kopf = b"\x00\xff\x51\x03" + tempo.to_bytes(3, "big") + b"\x00\xff\x58\x04\x04\x02\x18\x08"
    kopf += b"\x00\xff\x59\x02\x01\x00"  # G-Dur
    meta = b"MTrk" + struct.pack(">I", len(kopf) + 4) + kopf + b"\x00\xff\x2f\x00"

    mel = [(0, bytes([0xC0, 24]))]  # Nylon-Gitarre als Annäherung an die Kupfer-Saite
    tick = 0
    for takt in MELODIE:
        for note, viertel in takt:
            mel.append((tick, bytes([0x90, note, 90])))
            tick += viertel * tpq
            mel.append((tick, bytes([0x80, note, 0])))

    akk = [(0, bytes([0xC1, 89]))]  # Warm Pad
    for t, (a, b) in enumerate(AKKORDE):
        for j, akkord in enumerate((a, b)):
            start = (t * 4 + j * 2) * tpq
            for note in akkord:
                akk.append((start, bytes([0x91, note, 55])))
                akk.append((start + 2 * tpq, bytes([0x81, note, 0])))

    datei = b"MThd" + struct.pack(">IHHH", 6, 1, 3, tpq)
    datei += meta + spur_bytes(mel, "Weberin-Melodie") + spur_bytes(akk, "Akkorde")
    pfad.write_bytes(datei)


def main():
    rng = np.random.default_rng(1307)
    mel = melodiespur(rng)
    mel_nass = hall(mel, rng=rng)
    schreibe_wav(HIER / "weberin_melodie.wav", *(normalisieren(mel_nass),) * 2)

    pads = padspur()
    rauschen = rng.normal(0, 1, LAENGE) * 10 ** (-42 / 20)
    # Melodie leicht rechts, Pad leicht links (wie Geminis Skizze)
    links = 0.85 * mel_nass + 1.0 * pads + rauschen
    rechts = 1.0 * mel_nass + 0.75 * pads + np.roll(rauschen, 9973)
    spitze = max(np.max(np.abs(links)), np.max(np.abs(rechts)))
    f = 10 ** (-1 / 20) / spitze
    schreibe_wav(HIER / "weberin_skizze.wav", links * f, rechts * f)

    schreibe_midi(HIER / "weberin.mid")
    if shutil.which("ffmpeg"):
        for name in ("weberin_melodie", "weberin_skizze"):
            subprocess.run(
                ["ffmpeg", "-v", "error", "-y", "-i", str(HIER / f"{name}.wav"),
                 "-codec:a", "libmp3lame", "-q:a", "2", str(HIER / f"{name}.mp3")],
                check=True,
            )
    print(f"weberin.mid, weberin_melodie.wav, weberin_skizze.wav ({LAENGE / SR:.2f} s, {BPM} BPM)")


if __name__ == "__main__":
    main()
