use amigo_engine::Engine;

use threadwalker::states::Threadwalker;
use threadwalker::{input, settings};
use threadwalker::{SCREEN_H, SCREEN_W};

fn main() {
    // Einstellungen (Sprache, Lautstärken, Tasten) liegen neben dem Ordner
    // der Spielstände, nicht im Spielstand.
    let save_dir = threadwalker::systems::persistence::GamePersistence::new()
        .save_manager
        .save_dir();
    let game = Threadwalker::with_settings_file(settings::file_beside(&save_dir));

    Engine::build()
        .title("Threadwalker")
        .virtual_resolution(SCREEN_W as u32, SCREEN_H as u32)
        // Doppeltes Bild: jedes Pixel ist ein 2×2-Block.
        .window_size(SCREEN_W as u32 * 2, SCREEN_H as u32 * 2)
        // Das Spiel setzt die Belegung in `init` noch einmal samt der
        // umbelegten Tasten; so kennt die Engine sie schon vorher.
        .input_bindings(input::default_bindings())
        .build()
        .run(game);
}
