# Spec-Index

Feature-Specs mit Akzeptanzkriterien. Die Design-Specs (`threadwalker-spec.md`,
`scope-vertical-slice-plan.md`, `drehbuch-umsetzung.md`, `amigo-engine-access-spec.md`) stehen
nicht in dieser Tabelle.

| Reihenfolge | Spec | Status | Abhängig von |
| ----------- | ---- | ------ | ------------ |
| 1 | [meer](meer.md) – Welt 5, Stealth + Rätsel | todo | Kabinett (Schattenschlüssel) |
| 2 | [amboss](amboss.md) – Welt 6, Rhythmus-Schmieden | todo | Meer (Tiefenkoralle) |

## Backlog

Lücken, für die es noch keine Spec gibt (M3-Reihenfolge nach Scope-Plan §4):

- Grists Rezept-Crafting über alle Welten (`cross_world/crafting.rs`, Rezeptdaten)
- Sporenwolke (Welt 7, Sammeln): braucht die Eisenblüte vom Amboss
- Inverser Meridian (Welt 12): Dark Mirror des Hubs, nutzt den Iso-Kern wieder
- Archiv (Welt 13): Procgen-Kern aus dem Kabinett
- Verdrahtung der `TODO(M3)`-Systeme (Licht, Spatial Audio, Post-Processing je Welt)
