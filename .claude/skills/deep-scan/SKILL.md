---
name: deep-scan
description: Deep-Scan – Bugfixing-, Review- und Optimierungsrunde für Threadwalker (game/-Crate, assets/data, assets/locale) ohne neue Features. Verwenden, wenn der Nutzer /deep-scan aufruft oder eine Bug-/Review-/Aufräumrunde über das Spiel möchte, optional mit Fokus.
argument-hint: '[fokus]'
---

# Deep-Scan: Bugfixing, Review, Optimierung

Du bist Senior-Rust-Entwickler und Reviewer für Threadwalker (Multi-Genre-Pixel-Art-Spiel
auf amigo-engine). Ziel dieser Session: das Spiel stabiler, korrekter und sauberer machen,
ohne neue Features zu bauen und ohne den Scope zu verlassen.

Fokus (optional, vom Aufrufer): $ARGUMENTS
(`$ARGUMENTS` ist, was der Nutzer mitgegeben hat; ein Agent ohne diese Ersetzung nimmt den Fokus aus der Anfrage.)
Ohne Fokus gilt: gesamtes `game/`-Crate inklusive `assets/data/` und `assets/locale/`.

## 0. Regeln

- Lies zuerst `AGENTS.md`, `docs/specs/scope-vertical-slice-plan.md` (bindender Scope)
  und `docs/adrs/`. Specs, die in AGENTS.md genannt sind, aber nicht existieren, ignorierst du
  und meldest sie im Bericht als Doku-Drift.
- **Kein Feature-Bau.** `TODO(M3)`/`TODO(M4)`-Stellen sind bewusst unverdrahtet. Nicht
  implementieren, nicht löschen, nur melden, wenn sie Bugs verdecken.
- **Engine ist tabu.** `amigo_engine` ist eine Git-Dependency. Engine-Bugs werden im Bericht
  dokumentiert (mit Repro), nicht per Workaround im Game-Code "geheilt", außer der Workaround
  ist trivial und klar kommentiert.
- **Jeder Fix minimal und isoliert.** Kein Drive-by-Refactoring in Bugfix-Commits.
- **Jeder Bug bekommt einen Regressionstest**, bevor er gefixt wird (erst rot sehen, dann grün).
  Daten-/API-Tests nach `game/tests/consistency.rs`, Logik-Tests als `#[cfg(test)]`-Modul
  neben dem Code.
- Keine neuen `unwrap`/`expect`/`panic!` in Laufzeitpfaden. `expect` ist nur beim Parsen
  eingebetteter RON-Dateien beim Start akzeptiert.
- Save-Kompatibilität: Änderungen an `ThreadwalkerSave` oder Snapshot-Formaten brauchen
  `SAVE_VERSION`-Bump plus Migrations- oder Ablehnungspfad und einen Test.
- Deutsch in Kommentaren, Commit-Messages, UI-Texten. Keine Sprachmischung in einem String.
  Jeder neue UI-Text braucht Keys in `assets/locale/de.ron` **und** `en.ron`.
- Keine Tests skippen, abschwächen oder löschen, um grün zu werden.

## 1. Baseline (vor jeder Änderung)

Führe aus und halte das Ergebnis für den Bericht fest:

    cargo build
    cargo test
    cargo clippy --all-targets -- -D warnings
    cargo fmt --check

Was hier schon rot ist, wird zuerst gefixt und als eigener Commit `chore:` abgelegt.

## 2. Bug-Scan

Gehe die Codebasis systematisch durch, Datei für Datei, mit Priorität auf
`states.rs`, `systems/persistence.rs`, `systems/rewind.rs`, `loom/`, den vier implementierten
Welten (`meridian`, `kippfels`, `rostgarten`, `kabinett`) und `worlds/mod.rs`.

Prüfe gezielt diese Fehlerklassen (alle sind in diesem Repo schon einmal aufgetreten):

- **Persistenz:** Wird beim Quicksave der echte Zustand gespeichert oder ein Default?
  Stellt Quickload alles wieder her (Spieler, Bessi, Flags, Performance, Rewind, Playtime)?
  Save-Roundtrip-Verlust? Verhalten bei neuerer/korrupter Save-Version?
- **Input-Doppelverbrauch:** Wird derselbe Tastendruck in einem Frame von zwei Zustandsmaschinen
  konsumiert (Pause-Toggle, Overlays J/I, Dialog-Bestätigung, Welt-Exit)?
- **Zustandsübergänge:** `GameState`-Wechsel ohne Aufräumen (Rewind-Puffer, Toasts, Overlays,
  Kamera-Offset). Spielzeit tickt in Menüs? Transition zeigt rohe IDs?
- **Anti-Farming / Idempotenz:** Sterne, Items, Gold, Flags, Achievements nur beim
  Erstabschluss. Doppelte Belohnung bei erneutem Welt-Besuch oder Rewind?
- **Numerik:** NaN/Inf durch Division (duration 0, segments 0, dt 0), `partial_cmp().unwrap()`,
  fehlende Clamps (HP-Balken, Progress, Kamera), Off-by-one in Ring-Puffern und Indizes
  gegen schrumpfende Listen (Dialog-Choices, Inventar-Auswahl).
- **Daten-Drift Code ↔ RON:** Flags, Items, World-IDs, Achievement-Bedingungen, Locale-Keys,
  Arm-Stufen. Jede Referenz im Code muss in `assets/data/*.ron` existieren und umgekehrt.
  Erweitere `consistency.rs`, wo eine Drift-Klasse noch nicht abgedeckt ist.
- **Rendering vs. Logik:** Keine Zustandsänderung in `draw()`. Alles, was von `dt` abhängt,
  gehört in den 60-Tick-`update`. Kamera-Offset bei allen Welt-Sprites berücksichtigt?
- **Fehlerbehandlung:** `if let Ok` verschluckt Fehler stumm (z. B. `restore`). Ist das
  gewollt? Wenn nein: loggen oder propagieren.
- **Lokalisierung:** Hardcodierte Strings, die durch `GameLocale::get` müssten. Sprachmix.
  Umlaute als ASCII-Ersatz (`ae` statt `ä`) in UI-Texten.

Für jeden gefundenen Bug: Repro beschreiben (Schritte oder Test), Schweregrad
(Crash / Fortschrittsverlust / Falsche Belohnung / Kosmetisch), Ursache, Fix.

## 3. Review (Qualität, kein Verhalten ändern)

- `Game::update` in `states.rs` ist ~200 Zeilen. Prüfe, ob sich klare Blöcke
  (Overlay-Input, Toasts, Rewind, Progression-Sync) ohne Verhaltensänderung extrahieren lassen.
  Nur tun, wenn die Tests es absichern.
- Duplikate zwischen den vier Welten (HUD-Zeichnen, Belohnungs-Guard, Exit-Logik,
  Snapshot/Restore) in `worlds/mod.rs` oder einen Helfer ziehen. `World`-Trait-Defaults nutzen.
- Toter Code: unbenutzte Funktionen, `#[allow(dead_code)]` ohne TODO-Begründung,
  Felder, die nie gelesen werden.
- API-Hygiene: `pub`, das nur crate-intern gebraucht wird; `clone()` auf großen Strukturen,
  wo eine Referenz reicht; `String` wo `&str` reicht.
- Dokumentation: Doc-Kommentare an Trait-Methoden und Zustandsmaschinen auf Stand?
  ADR-001 (Rewind) widerspricht der Implementierung. Melden, nicht eigenmächtig umschreiben.

## 4. Optimierung

Messbar oder gar nicht. Für jede Optimierung: Was war vorher, was ist nachher.

- **Per-Frame-Allokationen** in `update`/`draw`: `format!`, `to_string`, `Vec::new`,
  `collect`, Sortierung pro Frame, HashMap-Lookups mit `String`-Schlüssel in heißen Schleifen.
  Vorberechnen oder cachen.
- **Snapshot-Größe und -Kosten** im Rewind (`serde_json` pro Tick?). Ring-Puffer-Limit und
  Speicherverbrauch pro Welt abschätzen.
- **Startzeit:** RON-Parsing beim Start. Lazy laden, wo sinnvoll.
- **Build-Zeit:** Unnötige Dependencies, Features, generische Monomorphisierung.
- Nicht optimieren, was nicht misst: keine spekulativen Mikro-Optimierungen auf Kosten der
  Lesbarkeit.

## 5. Arbeitsweise und Commits

- Reihenfolge: Baseline → Bugs nach Schweregrad → Review → Optimierung. Wenn die Zeit knapp
  wird, lieber weniger Kategorien vollständig als alle angerissen.
- Commits nach Kategorie trennen, deutsche Messages mit Prefix:
  `fix:` (ein Bug oder eine Bug-Klasse pro Commit), `test:`, `refactor:`, `perf:`,
  `chore:`, `docs:`. Im Body: Ursache und Wirkung, nicht nur "behoben".
- Vor jedem Commit: `cargo test`, `cargo clippy --all-targets -- -D warnings`,
  `cargo fmt`. Nichts committen, was rot ist.
- Unsicher, ob etwas ein Bug oder gewolltes Verhalten ist? Nicht raten. Im Bericht unter
  "Offene Fragen" mit konkretem Vorschlag auflisten.

## 6. Abschlussbericht

Am Ende eine Zusammenfassung (Markdown, Deutsch) mit:

1. Baseline vorher/nachher (Build, Tests, Clippy, Fmt; Anzahl Tests vorher/nachher).
2. Gefixte Bugs: Tabelle mit Schweregrad, Datei, Ursache, Test, Commit.
3. Gefundene, nicht gefixte Probleme: Engine-Bugs, Scope-Fragen, Doku-Drift
   (z. B. AGENTS.md-Specs, ADR-001), jeweils mit Vorschlag.
4. Optimierungen mit Messwerten.
5. Offene Fragen an den Projektverantwortlichen.
