use amigo_engine::prelude::*;

use crate::cross_world::dependencies::can_unlock_world;
use crate::cross_world::items::ItemCatalog;
use crate::loom::loom_renderer;
use crate::loom::world_node::WorldNode;
use crate::player::PlayerData;
use crate::systems::content_keys;
use crate::systems::localization::GameLocale;
use crate::worlds::WorldRegistry;

/// Zustand der Worldmap ("Das Loom").
pub struct LoomState {
    pub selected_node: usize,
    pub nodes: Vec<WorldNode>,
    pub camera_x: f32,
    pub camera_y: f32,
    /// Für Anzeigenamen von benötigten Items im Lock-Hinweis.
    item_catalog: ItemCatalog,
}

impl Default for LoomState {
    fn default() -> Self {
        Self::new()
    }
}

impl LoomState {
    pub fn new() -> Self {
        Self {
            selected_node: 0,
            nodes: Vec::new(),
            camera_x: 240.0,
            camera_y: 135.0,
            item_catalog: ItemCatalog::load_embedded(),
        }
    }

    /// Erstellt einen LoomState mit Nodes aus der WorldRegistry.
    pub fn from_registry() -> Self {
        let registry = WorldRegistry::load_embedded();
        let ordered_ids = registry.ordered_ids();

        // Connection-Index-Map bauen: world_id → index
        let id_to_idx: std::collections::HashMap<&str, usize> = ordered_ids
            .iter()
            .enumerate()
            .map(|(i, id)| (id.as_str(), i))
            .collect();

        let nodes: Vec<WorldNode> = ordered_ids
            .iter()
            .filter_map(|id| {
                let def = registry.get(id)?;
                let connections: Vec<usize> = def
                    .connections
                    .iter()
                    .filter_map(|c| id_to_idx.get(c.as_str()).copied())
                    .collect();

                Some(WorldNode {
                    id: def.id.clone(),
                    name: def.name.clone(),
                    subtitle: def.subtitle.clone(),
                    genre: def.genre.clone(),
                    x: def.position.0,
                    y: def.position.1,
                    color: Color::new(def.color.0, def.color.1, def.color.2, 1.0),
                    locked: def.locked,
                    base_locked: def.locked,
                    required_items: def.required_items.clone(),
                    connections,
                    visited: false,
                    completed: false,
                    star_rating: None,
                })
            })
            .collect();

        // Kamera auf Meridian zentrieren
        let cam_x = nodes.first().map(|n| n.x).unwrap_or(240.0);
        let cam_y = nodes.first().map(|n| n.y).unwrap_or(135.0);

        Self {
            selected_node: 0,
            nodes,
            camera_x: cam_x,
            camera_y: cam_y,
            item_catalog: ItemCatalog::load_embedded(),
        }
    }

    /// Leitet Lock-/Besucht-/Abgeschlossen-Status der Knoten aus dem
    /// Spielerstand ab. Idempotent und in beide Richtungen: Ein Schloss
    /// schließt sich wieder, wenn die Items fehlen (z. B. nach Quickload auf
    /// einen älteren Stand).
    pub fn sync_with_player(&mut self, player: &PlayerData) {
        for node in &mut self.nodes {
            let has_items = can_unlock_world(&node.required_items, &player.inventory);
            node.locked = node.base_locked && !has_items;
            node.visited = player.worlds_visited.contains(&node.id);
            node.completed = player.worlds_completed.contains(&node.id);
            node.star_rating = player.world_stars.get(&node.id).copied();
        }
    }

    /// Aktualisiert den Loom-State. Gibt Some(world_id) zurück wenn eine Welt betreten wird.
    pub fn update(&mut self, ctx: &mut GameContext, player: &mut PlayerData) -> Option<String> {
        self.sync_with_player(player);

        // Navigation: Pfeiltasten bewegen zwischen verbundenen Knoten
        let current_connections = self
            .nodes
            .get(self.selected_node)
            .map(|n| n.connections.clone())
            .unwrap_or_default();

        if ctx.input.pressed(KeyCode::ArrowLeft) || ctx.input.pressed(KeyCode::ArrowUp) {
            // Zum vorherigen verbundenen Knoten
            if let Some(&prev) = current_connections
                .iter()
                .rev()
                .find(|&&idx| idx < self.selected_node)
            {
                self.selected_node = prev;
            } else if self.selected_node > 0 {
                self.selected_node -= 1;
            }
        }

        if ctx.input.pressed(KeyCode::ArrowRight) || ctx.input.pressed(KeyCode::ArrowDown) {
            // Zum nächsten verbundenen Knoten
            if let Some(&next) = current_connections
                .iter()
                .find(|&&idx| idx > self.selected_node)
            {
                self.selected_node = next;
            } else if self.selected_node + 1 < self.nodes.len() {
                self.selected_node += 1;
            }
        }

        // Tab: direkt zum nächsten/vorherigen Knoten
        if ctx.input.pressed(KeyCode::Tab) {
            self.selected_node = (self.selected_node + 1) % self.nodes.len().max(1);
        }

        // Kamera sanft zum ausgewählten Knoten bewegen
        if let Some(node) = self.nodes.get(self.selected_node) {
            let lerp = 4.0 * crate::TICK_DT;
            self.camera_x += (node.x - self.camera_x) * lerp;
            self.camera_y += (node.y - self.camera_y) * lerp;
        }

        // Welt betreten mit Enter
        if ctx.input.pressed(KeyCode::Enter) || ctx.input.pressed(KeyCode::Space) {
            if let Some(node) = self.nodes.get(self.selected_node) {
                if !node.locked {
                    return Some(node.id.clone());
                }
            }
        }

        None
    }

    pub fn draw(&self, ctx: &mut DrawContext, _player: &PlayerData, locale: &GameLocale) {
        // Hintergrund
        loom_renderer::draw_background_particles(ctx, 0.0);

        // Kamera-Offset (zentriert auf ausgewählten Knoten)
        let cam_x = self.camera_x - 240.0;
        let cam_y = self.camera_y - 135.0;

        // Threads zwischen Welten (mit Kamera-Offset, pixelweise für alle Richtungen)
        for (index, node) in self.nodes.iter().enumerate() {
            for &target_index in &node.connections {
                if target_index >= self.nodes.len() || target_index <= index {
                    continue; // Jede Verbindung nur einmal zeichnen
                }
                let target = &self.nodes[target_index];
                let thread_color = if node.locked || target.locked {
                    Color::new(0.3, 0.3, 0.3, 0.25)
                } else {
                    Color::new(0.4, 0.5, 0.8, 0.35)
                };

                // Pixel-Linie zwischen den Knoten
                let dx = target.x - node.x;
                let dy = target.y - node.y;
                let steps = dx.abs().max(dy.abs()).max(1.0) as i32;
                for step in 0..=steps {
                    let t = step as f32 / steps as f32;
                    let x = node.x + dx * t - cam_x;
                    let y = node.y + dy * t - cam_y;
                    ctx.draw_rect(Rect::new(x - 0.5, y - 0.5, 1.0, 1.0), thread_color);
                }
            }
        }

        // Knoten zeichnen
        for (i, node) in self.nodes.iter().enumerate() {
            let is_selected = i == self.selected_node;
            let nx = node.x - cam_x;
            let ny = node.y - cam_y;

            let base_color = if node.locked {
                Color::new(0.3, 0.3, 0.3, 0.4)
            } else if node.completed {
                Color::new(
                    node.color.r * 0.7,
                    node.color.g * 0.7,
                    node.color.b * 0.7,
                    1.0,
                )
            } else {
                node.color
            };

            let color = if is_selected {
                Color::WHITE
            } else {
                base_color
            };

            // Knoten (Quadrat, wird später durch Sprites ersetzt)
            let size = if is_selected { 12.0 } else { 8.0 };
            ctx.draw_rect(
                Rect::new(nx - size / 2.0, ny - size / 2.0, size, size),
                color,
            );

            // Visited/Completed Indikator
            if node.completed {
                ctx.draw_rect(
                    Rect::new(nx - 2.0, ny - 2.0, 4.0, 4.0),
                    Color::new(1.0, 0.9, 0.3, 0.8),
                );
            } else if node.visited {
                ctx.draw_rect(
                    Rect::new(nx - 1.0, ny - 1.0, 2.0, 2.0),
                    Color::new(0.8, 0.8, 0.8, 0.6),
                );
            }

            // Lock-Symbol
            if node.locked {
                ctx.draw_text("X", nx - 3.0, ny - 4.0, Color::new(0.6, 0.2, 0.2, 0.8));
            }

            // Welt-Name bei Hover (nur ausgewählte)
            if is_selected {
                let name = locale.content(&content_keys::world_name(&node.id), &node.name);
                ctx.draw_text(&name, nx - 20.0, ny + size / 2.0 + 2.0, Color::WHITE);
            }
        }

        // Info-Panel
        if let Some(node) = self.nodes.get(self.selected_node) {
            crate::ui::loom_ui::draw_world_info_panel(ctx, node, locale);

            // Lock-Hinweis (Anzeigenamen statt roher Item-IDs)
            if node.locked {
                let items: Vec<String> = node
                    .required_items
                    .iter()
                    .map(|id| {
                        locale.content(&content_keys::item_name(id), self.item_catalog.name(id))
                    })
                    .collect();
                let hint = locale.get_fmt("loom_requires", &[("item", &items.join(", "))]);
                ctx.draw_text(&hint, 10.0, 210.0, Color::new(0.8, 0.3, 0.3, 0.8));
            }
        }

        // Controls
        ctx.draw_text(
            &locale.get("loom_controls"),
            8.0,
            4.0,
            Color::new(0.35, 0.35, 0.35, 0.6),
        );
    }

    /// Gibt den aktuell ausgewählten WorldNode zurück.
    pub fn selected_world_node(&self) -> Option<&WorldNode> {
        self.nodes.get(self.selected_node)
    }
}
