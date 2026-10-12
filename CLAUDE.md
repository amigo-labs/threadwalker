# THREADWALKER – Claude Code Context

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
- TD-, Artgen- und Audiogen-Specs liegen im amigo-engine-Repo, nicht hier.

## Current Phase
M1 (Vertical Slice: Meridian, Kippfels, Rostgarten, Kabinett) ist implementiert.
Nächster Schritt: M2 Decision Gate (Playtest, Scope-Entscheidung) – siehe Scope-Plan §5.
Systeme mit `TODO(M3)`/`TODO(M4)` sind bewusst noch nicht verdrahtet.

## Conventions
- All game data in RON (assets/data/)
- Hot-reloadable assets in dev mode
- Pixel art at 480x270 virtual resolution
- All game state serializable (save/load)
- Game uses `amigo_engine::scene::SceneAction` for state transitions
- `/deep-scan [fokus]` startet eine Bugfix-/Review-/Optimierungs-Runde (siehe `.claude/commands/deep-scan.md`)
