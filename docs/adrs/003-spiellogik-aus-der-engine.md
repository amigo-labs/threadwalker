# ADR-003: Spiellogik kommt aus der Engine, Level aus Daten

Status: angenommen (2026-12-02)

## Kontext

Bis M3 hat das Spiel die Engine fast nur für Fenster, Zeichnen, Eingabe und Sprite-Laden benutzt.
Jede Welt bringt ihre Logik selbst mit (Kachel-Kollision, Kamera, Tower Defense, Plattform-Physik),
Level stehen als Rust-Code in den Welt-Modulen. Die Regel „die Engine ist tabu“ im Spiel-Repo hat
das begünstigt. Gewünscht ist das Gegenteil: Entwickelt wird in der Engine, das Spiel besteht aus
Daten und dünnem Klebecode.

Die Bestandsaufnahme (`docs/engine-bestandsaufnahme.md`) zeigt, was die Engine heute trägt:
Level als Daten und der Editor funktionieren, Spiellogik aus der Engine gibt es bis auf Kamera,
Licht und Zeichenreihenfolge nicht.

## Entscheidung

1. **Erst Daten, dann Logik.** Level wandern Welt für Welt aus dem Rust-Code in
   `assets/levels/<welt>.amigo` (Format der Engine, RON). Das Spiel lädt sie mit
   `ctx.load_level` und baut seine Welt daraus; die Logik bleibt zunächst im Spiel. Danach zieht
   gemeinsame Logik in die Engine, zuerst die Kachel-Kollision, zuletzt die Genre-Module.
2. **Engine-Arbeit geschieht im Engine-Repo.** Die Regel „die Engine ist tabu“ entfällt. An ihre
   Stelle tritt: Was mehrere Welten oder andere Spiele brauchen, wird in amigo-engine gebaut, mit
   eigener Spec und eigenem PR dort. Das Spiel-Repo ändert keinen Engine-Code und zieht nur
   Versionen (`rev` in `game/Cargo.toml`). Ein Rev-Bump bleibt ein eigener Commit.
3. **Das Spiel rechnet weiter in f32.** Threadwalker ist ein Einzelspieler-Spiel ohne Replays
   oder Lockstep; die Determinismus-Regel der Engine (Festkomma) gilt für ihre Simulation, nicht
   für dieses Spiel. Neue Engine-Bausteine, die das Spiel braucht (Kachel-Kollision), werden so
   gebaut, dass sie mit f32 und mit Festkomma nutzbar sind.
4. **Editor und Agent-Schnittstelle sind Entwicklungs-Schalter.** `--features editor` (F9 öffnet
   den Level-Editor, Schnellladen liegt dann auf F8) und `--features api`.

## Folgen

- Level sind im Editor bearbeitbar, sobald eine Welt umgezogen ist.
- Die Tests der Welten bleiben und sichern das Verhalten beim Umzug.
- Lücken der Engine werden sichtbar und dort geschlossen, statt im Spiel umgangen.
- Bis eine Lücke geschlossen ist, darf das Spiel sie mit Klebecode überbrücken; der Klebecode
  nennt die Engine-Lücke im Kommentar.

## Reihenfolge

Kabinett (Pilot), dann die übrigen Draufsicht-Welten (Sporenwolke, Meer, Meridian), Kippfels,
Rostgarten. Amboss und Frequenz haben keine Karte und folgen erst mit den Genre-Modulen.
