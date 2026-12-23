use super_mario::cfg::{GAME_HEIGHT, GAME_WIDTH};
use super_mario::game_manager::GameManager;

fn main() {
    let mut game_state_manager =
        GameManager::new("uMario - www.LukaszJakowski.pl", GAME_WIDTH, GAME_HEIGHT);
    game_state_manager.music_manager.play_music();

    let texture_creator = game_state_manager.canvas.texture_creator();
    game_state_manager.start_loop(&texture_creator);
}
