use amigo_engine::Engine;

use threadwalker::states::Threadwalker;
use threadwalker::{SCREEN_H, SCREEN_W};

fn main() {
    let game = Threadwalker::new();

    Engine::build()
        .title("Threadwalker")
        .virtual_resolution(SCREEN_W as u32, SCREEN_H as u32)
        // Doppeltes Bild: jedes Pixel ist ein 2×2-Block.
        .window_size(SCREEN_W as u32 * 2, SCREEN_H as u32 * 2)
        .build()
        .run(game);
}
