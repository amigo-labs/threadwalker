# THREADWALKER – Agent Context

Anleitung für jeden Coding-Agent in diesem Repo (Claude Code liest sie über `CLAUDE.md`, das nur diese Datei importiert).

## Project
Multi-genre pixel art adventure game built on Amigo Engine.
13 worlds, each a different genre (TD, Platformer, RPG, Shmup, etc.).

## Architecture
- Engine: amigo-engine (git dependency) – provides Game trait, ECS, rendering, input, audio, UI
- Game: `game/` crate, implements engine's `Game` trait
- Each world is a module under `game/src/worlds/`
- Player (Amigo), companion (Bessi), inventory persist across worlds
- Cross-world items create dependencies between worlds

## Engine API (amigo-engine)
- `Game` trait: `init(&mut self, ctx: &mut GameContext)`, `update(&mut self, ctx: &mut GameContext) -> SceneAction`, `draw(&self, ctx: &mut DrawContext)`
- `Engine::build()` → `EngineBuilder` → `.title()`, `.virtual_resolution()`, `.window_size()`, `.build().run(game)`
- `GameContext`: ECS world, input, time, camera, audio, resources, save manager
- `DrawContext`: `draw_sprite()`, `draw_rect()`, `draw_text()`, `draw_tilemap_colored()`
- `UiContext`: immediate-mode pixel UI (buttons, panels, text, sliders)
- Fixed 60 tick/sec update loop, variable frame rate rendering

## Specs (read these first!)
- `docs/specs/scope-vertical-slice-plan.md` – Verbindlicher Scope, Meilensteine M0–M4
- `docs/specs/threadwalker-spec.md` – Story, worlds, characters (GDD)
- `docs/specs/drehbuch-umsetzung.md` – Umsetzung des Drehbuchs (Flags, Arm, Vela)
- `docs/specs/amigo-engine-access-spec.md` – Engine-Zugriff
- `docs/adrs/001-rewind-system.md` – Rewind (Engine-Feature geplant, Game-Layer-Übergang implementiert)
- `docs/adrs/002-aufloesung-und-sprites.md` – 640×360, 32-Pixel-Tiles, 64-Pixel-Figuren, Sprites als `.aseprite`
- `docs/adrs/003-spiellogik-aus-der-engine.md` – Level als `.amigo`-Daten, Logik zieht in die Engine; `docs/engine-bestandsaufnahme.md` sagt, was die Engine heute trägt
- TD-, Artgen- und Audiogen-Specs liegen im amigo-engine-Repo, nicht hier.

## Current Phase
M1 (Vertical Slice: Meridian, Kippfels, Rostgarten, Kabinett) ist implementiert.
Der M2-Playtest steht noch aus; auf Wunsch wurde trotzdem mit M3 begonnen: Meer (Welt 5),
Amboss (Welt 6), Sporenwolke (Welt 7) und Frequenz (Welt 8) sind gebaut (Feature-Specs
`docs/specs/meer.md`, `amboss.md`, `sporenwolke.md`, `frequenz.md`, je eine manuelle
Spielgefühl-Abnahme offen). Auf „mach das Spiel fertig“ folgten Welt 9–13: Knochenhain
(`knochenhain.md`), Parlament (`parlament.md`), Glaszeit (`glaszeit.md`), Inverser Meridian
(`inverser-meridian.md`) und das Archiv (`archiv.md`: Roguelike-Lauf durch drei Fragment-Räume,
Gespräch mit Vela, Ende A mit Kampf oder geheimes Ende B, Epilog, Abspann). Alle 13 Welten sind
damit spielbar, die Geschichte hat ihr Ende.
ADR-002 Schritt 3 ist durch: Das Spiel rendert in 640×360, alle acht gebauten Welten zeichnen mit
geladenen Sprites auf 32-Pixel-Feldern mit 64-Pixel-Figuren (Ausnahme: Amigo ist in der Frequenz
ein Lichtpunkt). Der Kippfels hat dafür ein flacheres Level bekommen (Boden und Decke müssen
gleichzeitig im Bild sein), der Rostgarten eine große Karte, über die die Kamera dem Cursor folgt
(`kippfels-sprites.md`, `rostgarten-sprites.md`). Die Grafiken sind erzeugte Platzhalter. Vorbild
für weitere Welten: `sprite_or` in `worlds/mod.rs` und die Sprite-Tests in `worlds/kabinett`.
Seit ADR-003 ziehen die Level in `.amigo`-Dateien und die Logik schrittweise in die Engine.
Alle sechs Welten mit Karte sind umgezogen: Kabinett (Pilot), Sporenwolke, Meer, Meridian,
Kippfels und Rostgarten (`<welt>-level-daten.md`): Karte in `assets/levels/<welt>.amigo`, Kachelblatt `<welt>/tiles`,
im Editor bearbeitbar (`cargo run -p threadwalker --features editor`, F9). Jede Welt meldet dem
Editor in `init` ihr Level und ihre Entity-Typen (`ctx.set_editor_level`,
`ctx.set_editor_entity_types`), dann öffnet F9 das Level der gespielten Welt. Amboss und Frequenz
haben keine Karte. Vorbild für neue Welten:
`SporenwolkeWorld::from_level` (mehrere Ebenen, Entities je Art) und `MeerWorld::from_level`
(Routen als Pfade), `MeridianWorld::from_level` (Figuren und Gebäude als Entities), `RostgartenWorld::from_level` (Weg aus Eckpunkten). Erste
Logik aus der Engine: die Kachel-Kollision (`move_box`, `box_overlaps_solid` aus dem Prelude) in
Kabinett, Meer, Sporenwolke, Meridian und Kippfels. Was fest ist, steht im Level: Die Wand-Ebenen
tragen `solid: true` (im Editor das Häkchen „Solid“), die Welten fragen `level.is_solid` bzw.
`solid_grid` (`feste-ebenen.md`). Eine neue Welt liest Wände nie über einen Ebenen-Namen.
Ebenen, die eine Welt nicht beim Namen kennt, zeichnet sie unverändert über ihrem Boden
(`extra_layers` / `draw_extra_layers` in `worlds/mod.rs`, `weitere-ebenen.md`); so erscheint eine im
Editor angelegte Ebene im Spiel.
Eingabe läuft über Aktionen aus `assets/input.ron` (Tastatur, Gamepad), mit Einstellungsmenü und
`settings.ron` (`eingabe-einstellungen.md`); ein erster erzeugter Satz Töne samt Weberin-Melodie
spielt (`ton.md`). Golden-Replays der Referenzspieler und ein Tick-Budget prüfen die Welten
(`replays.md`, `tick-budget.md`). Diese vier Specs sind gebaut, ihre Abnahme (`spec-check`) und
die manuellen Punkte (Gamepad am Gerät, Töne abhören) stehen aus.
Systeme mit `TODO(M3)`/`TODO(M4)` sind bewusst noch nicht verdrahtet.

## Gotchas

- **Der Locale-Scanner in `game/tests/consistency.rs` findet nur String-Literale** in
  `locale.get("…")`-Aufrufen (auch von rustfmt umbrochene); ein Key aus einer Konstante oder
  `format!` fällt durch. Solche Keys
  braucht ein eigener Test (Vorbild: `ac14_indirect_locale_keys_exist_in_both_languages` im Amboss).
  Umgekehrt löst schon ein Doc-Kommentar mit einem Locale-Aufruf samt Platzhalter-Key den Scanner aus.
- **Space betritt eine Welt aus dem Loom.** Eine Welt, die auf gehaltenes Space reagiert, muss erst
  ein Loslassen abwarten (Vorbild: `look_armed` im Meer).
- **Ohne Fenster sichtbar machen:** `DrawContext` sammelt Rechtecke als `SpriteInstance` (Position,
  Größe, `tint`); headless ist kein Font geladen, Text fehlt also. Ein Wegwerf-Rasterizer über diese
  Liste (z. B. als PPM) reicht für eine Sichtprüfung von Layout und Farben.
- **Eine Taste mit zwei Bedeutungen je nach Abstand bestraft knappes Verfehlen.** In der Sporenwolke
  legte „Aktion“ außerhalb der Bindereichweite einen neuen Köder und vertrieb den fressenden
  Symbionten. Solche Doppelbelegungen brauchen einen Zustand, in dem die zweite Bedeutung ruht.
- **Ein Lösbarkeits-Bot beweist wenig, solange er auf einem Polster lebt.** Der Referenzspieler der
  Frequenz bestand, obwohl ihn Phase 2 dreimal traf. Der Test muss die Ressource mitprüfen (dort:
  Resonanz fällt nie unter 100), und „Feind entkommen“ darf nie als „Feind erledigt“ zählen.
- **Die Engine-Kamera ist mittig verankert und startet bei (0, 0).** Wer in Welt-Koordinaten ab der
  Ecke oben links zeichnet, muss die Kamera auf die Bildmitte setzen (`Threadwalker::init`), sonst
  ist das Bild um einen halben Bildschirm verschoben. Headless fällt das nicht auf; der Test
  `camera_shows_the_view_with_the_design_area_centred` prüft es.
- **Ein Fenster gibt es auch ohne GPU.** Xvfb plus der Software-Vulkan-Treiber lavapipe lassen das
  echte Spiel in der Cloud-Session laufen, mit Schrift; `xdotool` sendet Tasten, `import` macht
  Aufnahmen. Anleitung in `docs/art/fenster-1080p/README.md`. So fielen der Kamera-Fehler und die
  fehlenden Umlaute auf, die headless unsichtbar waren.
- **Die Engine-Schrift kennt nur ASCII.** Das Spiel lädt deshalb `assets/fonts/threadwalker_pixel.ttf`
  (Engine-Schrift plus Umlaute, ß, Gedankenstriche). Ein neues Sonderzeichen in Texten oder Daten
  braucht eine Glyphe dort (`assets/fonts/erweitern.py`), sonst bleibt es im Bild leer; ein Test
  prüft das.
- **`assets/sprites/` lädt die Engine komplett**, jede PNG- und `.aseprite`-Datei, als Sprite mit dem
  Pfad als Namen (`meer/wache`). Vorschaubilder und Entwürfe gehören nach `docs/art/`. Tags einer
  `.aseprite`-Datei werden Animationen (`amigo/lauf`). Farben geladener Sprites stimmen; Farben
  aus `Color::new` erscheinen heller (linear nach sRGB).
- **Ein `.aseprite` mit N Bildern ist zugleich ein Kachelblatt.** Die Engine legt die Bilder
  nebeneinander auf eine Textur; `draw_frame_ex(name, i, …)` zeichnet Bild i, und der Editor nimmt
  dieselbe Datei als Kachelblatt (Kachel-Nummer = Bild + 1). So brauchen Spiel und Editor nur eine
  Datei (`assets/sprites/kabinett/tiles.aseprite`).
- **Der Editor ist strenger als der Level-Lader des Spiels.** Einen geschlossenen Pfad aus zwei
  Punkten lädt das Spiel, der Editor öffnet die Datei dann nicht. Eine erzeugte Level-Datei immer
  einmal im Editor öffnen (F9 in der Welt).
- **Mit `--features editor` gehört F9 dem Editor**, Schnellladen liegt dann auf F8.
- **Die Kante eines festen Felds gehört zum Fels.** Eine Box, deren Unterkante genau auf
  `Reihe * TILE` liegt, steckt für die Kollision schon drin und bewegt sich nicht mehr. Start- und
  Testpositionen brauchen eine Haaresbreite Abstand (Kippfels: 0,1 Pixel).
- **Ein Spielstand trägt eine CRC32-Prüfsumme in `meta.json`.** Wer `data.json` für eine Prüfung im
  Fenster von Hand ändert, muss `checksum` neu berechnen (`zlib.crc32`), sonst lädt F9 nichts.
- **Das Spiel fragt Aktionen ab, keine Tasten** (`game/src/input.rs`, Belegung aus `assets/input.ron`).
  Die Engine füllt `ctx.actions` vor jedem Tick; ein Test, der Tasten in `ctx.input` einspielt, muss
  danach `ctx.update_actions()` rufen, und ein selbst gebauter `GameContext` braucht
  `ctx.bindings = input::default_bindings()`, sonst kommt kein Druck an. Eine neue Taste ist eine neue
  Aktion in `input.ron` und in `act::ALL`.
- **Ton entsteht im Spiel, nicht aus Dateien** (`game/src/sound.rs`, Spec `ton`). Ein Effekt gehört in
  `update` einer Welt (Unterschied vor/nach `step`), nie in `step`: Über `step` laufen Referenzspieler
  und Aufzeichnungen. Tests zählen mit `AudioManager::new_silent` und `playing_count`; ein
  `GameContext::new` ohne das stumme Backend würde beim ersten geladenen Ton ein Audiogerät öffnen.
- **Welt-HUD und Hinweise gehören in den Rand**, nicht auf die Karte: `HUD_ROW1`/`HUD_ROW2` oben,
  `HINT_X`/`HINT_Y` unten (`game/src/lib.rs`).

## Conventions
- All game data in RON (assets/data/)
- Hot-reloadable assets in dev mode
- Pixel art at 640×360 virtual resolution (ADR-002), 32-Pixel-Tiles, 64-Pixel-Figuren. Welten zeichnen in Entwurfskoordinaten: (0,0)–(480,270) sitzt mittig im Bild, das Bild reicht von `VIEW_LEFT`/`VIEW_TOP` bis `VIEW_RIGHT`/`VIEW_BOTTOM`; Konstanten `SCREEN_*`, `DESIGN_*`, `VIEW_*` und `view_rect()` in `game/src/lib.rs`.
- All game state serializable (save/load)
- Game uses `amigo_engine::scene::SceneAction` for state transitions
- Skill `deep-scan [fokus]` startet eine Bugfix-/Review-/Optimierungs-Runde (`.agents/skills/deep-scan/SKILL.md`)
- Neue Features und Verhaltensänderungen laufen über den gemeinsamen Spec-Workflow (`spec` → `spec-build` → `spec-check`, Bugs mit `spec-fix`, Gates mit `qa`) aus [amigo-labs/skills](https://github.com/amigo-labs/skills); Regeln im verwalteten Block "Spec-driven workflow" unten, Projektdaten im "Spec workflow profile". Skills liegen in `.agents/skills/` (jeder Agent) und werden nach `.claude/skills/` gespiegelt; `node .agents/sync.mjs` aktualisiert sie.

## Spec workflow profile

Projektdaten, die die gemeinsamen Spec-Skills (`spec`, `spec-build`, `spec-check`, `spec-extract`, `spec-fix`, `qa`) über diese Schlüssel nachschlagen.

- **Design spec** — `docs/specs/threadwalker-spec.md` (GDD: Story, Welten, Figuren), `docs/specs/scope-vertical-slice-plan.md` (verbindlicher Scope, Meilensteine M0–M4), `docs/specs/drehbuch-umsetzung.md`, `docs/specs/amigo-engine-access-spec.md`.
- **Spec index** — `docs/specs/README.md` (anlegen, sobald die erste Feature-Spec entsteht).
- **Decisions** — ein ADR `docs/adrs/NNN-<slug>.md` mit der nächsten freien Nummer (Vorbild `001-rewind-system.md`).
- **Code map** — `game/` (implementiert den `Game`-Trait der Engine), je Welt ein Modul unter `game/src/worlds/`, Spieler / Bessi / Inventar weltübergreifend; Spieldaten in RON unter `assets/data/`, Texte unter `assets/locale/`; Level als `.amigo`-Dateien unter `assets/levels/` (ADR-003); die Engine ist eine Git-Dependency (`amigo_engine`). Engine-Code wird nicht hier geändert, sondern im Repo amigo-engine mit eigener Spec und eigenem PR; das Spiel zieht nur Versionen.
- **Spec questions** — Welche Welt(en), oder weltübergreifend (Spieler, Bessi, Inventar, Querverweise zwischen Welten)? Liegt es im Scope des aktuellen Meilensteins (Scope-Plan)? Ändert sich der Spielstand (`ThreadwalkerSave`, Save-Version, Migration)? Neue Texte für alle Locales? Front matter: `worlds: [meridian | kippfels | rostgarten | kabinett | …]`.
- **AC subject** — „Das Spiel …“.
- **Performance AC example** — „Ein Update-Tick der Welt Rostgarten dauert im Headless-Smoke-Test unter 2 ms (Release-Build)“.
- **Tests** — Logik-Tests als `#[cfg(test)]`-Modul neben dem Code, Daten- und API-Konsistenz in `game/tests/consistency.rs`, Headless-Smoke-Test ohne Fenster (Update und Draw). Roter Lauf: `cargo test -p threadwalker <test_name>`. Manuell nur, was ein Fenster, Grafik- oder Spielgefühl braucht.
- **CI-only checks** — keine. Der CI-Workflow (`.github/workflows/ci.yml`) läuft bei jedem Push und Pull Request und führt genau die Gates `full` aus (`node .agents/skills/qa/scripts/gates.mjs full`), dieselben wie lokal; es gibt keinen Job, den nur CI ausführen kann.
- **Build check** — `cargo check --workspace` (System-Libs zuerst, siehe `.claude/hooks/session-start.sh`).
- **Conventions** — „Conventions“ oben (Daten in RON, alles serialisierbar, 640×360 mit mittigem Entwurfsbereich, `SceneAction`); keine neuen `unwrap` / `expect` / `panic!` in Laufzeitpfaden; Save-Änderungen erhöhen die Save-Version mit Migration; `TODO(M3)` / `TODO(M4)` bleiben unverdrahtet; Engine-Arbeit gehört ins Engine-Repo (ADR-003), Klebecode für eine Engine-Lücke nennt die Lücke im Kommentar.
- **Stopping points** — eine neue Dependency, eine Änderung am Spielstandformat, etwas außerhalb des aktuellen Meilensteins, ein Test, der deaktiviert werden müsste, eine Entscheidung, die ein ADR braucht, ein AC, das sich als falsch erweist.
- **Sizing** — eine Session baut etwa eine M-Aufgabe (~400 geänderte Zeilen); Größeres wird in mehrere Specs geteilt.
- **Commits** — Conventional Commits, Beschreibung auf Deutsch, Scope nach Welt oder System (`kippfels`, `kabinett`, `bessi`, `journal`, `rewind`, `ui`, `i18n`, `engine`, …). Beispiel: `feat(kippfels): Dornen fallen nach dem zweiten Treffer (AC-02, AC-03)`.
- **Language** — Specs, Commit-Beschreibungen und Doku auf Deutsch; Code und Code-Kommentare wie im Bestand.
- **Branches** — Änderungen kommen über PRs nach `main`; Feature-Branch `feat/<spec-name>`.

<!-- amigo-skills:begin spec-workflow -->
<!-- Managed by .agents/sync.mjs from amigo-labs/skills (agents-md/). Edit it there, not here. -->

## Spec-driven workflow

Features are built spec-driven: first a feature spec `docs/specs/<name>.md` with testable acceptance criteria, then the implementation with tests, then an independent acceptance check. The project specifics (design spec, where decisions go, code map, tests, commits) are in the **spec workflow profile** of this file; the skills read it.

The skills live in `.agents/skills/` (read by Codex, Gemini CLI, Copilot, Cursor, OpenCode and others) and are mirrored to `.claude/skills/` for Claude Code. They are vendored from [amigo-labs/skills](https://github.com/amigo-labs/skills): change them there and run `node .agents/sync.mjs`, never edit the copies here. Skills only this repository has live in `.agents/skills/` too and are mirrored the same way.

| Skill | Purpose |
| ----- | ------- |
| `spec <name>` | Write or revise a feature spec with acceptance criteria and a clarification pass |
| `spec-build <name>` | Implement a feature spec test-first, one commit series per AC block, independent verifier loop |
| `spec-check <name>` | Independent acceptance against a full gate run; only it sets `status: implemented` |
| `spec-extract` | Spec from existing code, or current-state analysis of an open spec |
| `spec-fix <bug>` | Bug fix: root cause, regression test that is red first, minimal fix |
| `qa` | Full gate run (`.agents/gates.json`, mirrors CI) |

An agent that cannot invoke skills by name reads `.agents/skills/<name>/SKILL.md` and follows it. At the start of a task, an agent without a session-start hook runs `node .agents/skills/qa/scripts/open-specs.mjs` to see the open feature specs.

Two kinds of spec live in `docs/specs/`:

| Kind | Status | Owns |
| ---- | ------ | ---- |
| Design spec (named in the profile) | `status: draft`, no acceptance criteria | Architecture, data model, the decisions |
| Feature spec `docs/specs/<name>.md` | `status: todo` / `implemented`, `## Acceptance criteria` | One feature: what it does, how we prove it |

A feature spec references the design-spec sections it builds on and never contradicts them. A feature that needs an architectural decision (cross-crate or cross-package boundary, file format, new dependency, public API shape) gets a decision where the profile says, in the same commit as the spec. The spec index (profile **Spec index**, default `docs/specs/README.md`) lists the feature specs: order, dependencies, done, and the backlog of gaps not yet written as specs.

### Triage

Classify every new input before touching code:

| Input | Approach |
| ----- | -------- |
| New feature or changed behavior ("I want …", "it should …") | Start `spec`, no code before the spec. If the user says "just do it", implement directly. |
| Request touches an existing feature spec | Revise that spec in `spec`'s revision mode, never create a second one |
| Unclear whether small change or feature | Exactly one question: "Capture as spec" / "Implement directly" |
| Bug fix | `spec-fix`: directly, always with a regression test that is red before the fix. If the fix changes specified behavior, revise the spec too. |
| Refactoring, tooling, docs, questions | Directly, no spec |
| "Carry on", "build X", "implement the spec" | `spec-build <name>` |
| "Is X done?", acceptance after manual implementation | `spec-check <name>` |
| Document existing behavior | `spec-extract <area>` |

Only `spec-check` sets a spec to `status: implemented` — never by hand.

### Keeping knowledge

Project knowledge belongs in the repository, not on one machine:

- **Pitfalls and non-obvious knowledge** → `## Gotchas` in this file. Only what cannot be read from code or git history; no noise.
- **Architecture decisions** → where the profile's **Decisions** entry says.
- **Feature-local decisions** → `## Decisions` of the feature spec, with the reason.
- **Progress of a feature** → `## Evidence` of the feature spec (there is no separate status file).
- **Never** into an agent's private memory (e.g. Claude Code auto memory): it stays on one machine.

### Quality gates

- **Run the `qa` skill before finishing any coding task** and report the result. The gate commands are in `.agents/gates.json`: `stop` (seconds: formatting, clippy on the changed crates — the Claude Code Stop hook runs it after every turn that changed code), `fast` (before every commit — the Claude Code commit gate refuses a commit while one is red; other agents run `node .agents/skills/qa/scripts/gates.mjs fast` before committing) and `full` (mirrors CI, `node .agents/skills/qa/scripts/gates.mjs full`).
- **Fix the cause, never lower the gates.** No suppressions (the list is `suppressions` in `.agents/gates.json`), no weakened, skipped or ignored tests. The Claude Code guard hook refuses new suppressions; a justified one is added by the user.
- **Don't loosen the gate configuration**: `.agents/gates.json`, `.agents/skills/qa/scripts/`, `.claude/settings.json` and `.claude/hooks/` change only on the user's explicit request.
- Where a gate names a `fix` command (formatting, lint autofix), that fix is allowed; everything else is fixed in the code. Where a gate has a `note`, follow it.
- `STOP_GATE=off` / `COMMIT_GATE=off` in the environment switch the Claude Code Stop hook / commit gate off, e.g. for a bulk migration — only on the user's request.

<!-- amigo-skills:end spec-workflow -->
