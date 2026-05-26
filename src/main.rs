use tetris::game::Game;
use tetris::interface::SDLUserInterface;

fn main() {
    let game = Game::default();
    let mut interface = SDLUserInterface::new(game);

    interface.run();
}
