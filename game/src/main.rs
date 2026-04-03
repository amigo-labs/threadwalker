use amigo_engine::Engine;

mod states;
mod loom;
mod player;
mod bessi;
mod worlds;
mod story;
mod cross_world;
mod ui;
mod systems;

use crate::states::Threadwalker;

fn main() {
    let game = Threadwalker::new();

    Engine::build()
        .title("Threadwalker")
        .virtual_resolution(480, 270)
        .window_size(960, 540)
        .build()
        .run(game);
}
