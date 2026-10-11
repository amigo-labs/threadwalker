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
- `docs/specs/threadwalker-spec.md` – Story, worlds, characters
- `docs/specs/amigo-td-spec.md` – TD gameplay (for Rostgarten world)
- `docs/specs/amigo-td-ui-spec.md` – UI/UX patterns
- `docs/specs/amigo-artgen-spec.md` – Art generation pipeline
- `docs/specs/amigo-audiogen-spec.md` – Audio generation pipeline

## Current Phase
Phase 0: Worldmap (Loom) + Navigation + Amigo core + World loading

## Conventions
- All game data in RON (assets/data/)
- Hot-reloadable assets in dev mode
- Pixel art at 480x270 virtual resolution
- All game state serializable (save/load)
- Game uses `amigo_engine::scene::SceneAction` for state transitions
- `/deep-scan [fokus]` startet eine Bugfix-/Review-/Optimierungs-Runde (siehe `.claude/commands/deep-scan.md`)
