use amigo_engine::Engine;

use threadwalker::states::Threadwalker;

fn main() {
    let game = Threadwalker::new();

    Engine::build()
        .title("Threadwalker")
        .virtual_resolution(480, 270)
        .window_size(960, 540)
        .build()
        .run(game);
}
