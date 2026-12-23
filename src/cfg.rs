use sdl2::sys::SDL_KeyCode;

pub const GAME_HEIGHT: u32 = 448;
pub const GAME_WIDTH: u32 = 800;
pub const MIN_FRAME_TIME: u32 = 16;
pub const MAX_MOVE_L: i32 = 4;
pub const SMALL_X: i32 = 24;
pub const SMALL_Y: i32 = 32;
pub const BIG_X: i32 = 32;
pub const BIG_Y: i32 = 64;

pub struct CFG {
    pub move_pressed: bool,
    pub key_menu_pressed: bool,
    pub key_s: bool,
    pub key_w: bool,
    pub key_a: bool,
    pub key_d: bool,
    pub key_shift: bool,
    pub key_a_pressed: bool,
    pub key_d_pressed: bool,
    pub key_space: bool,
    pub first_dir: bool,
    pub mouse_left_pressed: bool,
    pub mouse_right_pressed: bool,
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub can_move_backward: bool,
    pub key_id_a: i32,
    pub key_id_d: i32,
    pub key_id_s: i32,
    pub key_id_space: i32,
    pub key_id_shift: i32,
    pub quit_game: bool,
}

impl CFG {
    pub fn reset_keys(&mut self) {
        *self = CFG {
            move_pressed: false,
            key_menu_pressed: false,
            key_s: false,
            key_w: false,
            key_a: false,
            key_d: false,
            key_shift: false,
            key_a_pressed: false,
            key_d_pressed: false,
            key_space: false,
            can_move_backward: self.can_move_backward,
            first_dir: self.first_dir,
            mouse_left_pressed: self.mouse_left_pressed,
            mouse_right_pressed: self.mouse_right_pressed,
            mouse_x: self.mouse_x,
            mouse_y: self.mouse_y,
            key_id_a: self.key_id_a,
            key_id_d: self.key_id_d,
            key_id_s: self.key_id_s,
            key_id_shift: self.key_id_shift,
            key_id_space: self.key_id_space,
            quit_game: self.quit_game,
        }
    }
}

impl Default for CFG {
    fn default() -> Self {
        Self {
            move_pressed: false,
            key_menu_pressed: false,
            key_s: false,
            key_w: false,
            key_a: false,
            key_d: false,
            key_shift: false,
            key_a_pressed: false,
            key_d_pressed: false,
            key_space: false,
            first_dir: false,
            mouse_left_pressed: false,
            mouse_right_pressed: false,
            mouse_x: 0,
            mouse_y: 0,
            can_move_backward: true,
            key_id_a: SDL_KeyCode::SDLK_a as i32,
            key_id_d: SDL_KeyCode::SDLK_d as i32,
            key_id_s: SDL_KeyCode::SDLK_s as i32,
            key_id_shift: SDL_KeyCode::SDLK_LSHIFT as i32,
            key_id_space: SDL_KeyCode::SDLK_SPACE as i32,
            quit_game: false,
        }
    }
}

pub fn get_key_string(key_id: i32) -> Option<String> {
    if key_id >= 97 && key_id <= 122 {
        return char::from_u32(key_id as u32).map(|c| c.to_ascii_uppercase().to_string());
    }
    if key_id >= 48 && key_id <= 57 {
        return char::from_u32(key_id as u32).map(|c| c.to_string());
    }

    match key_id {
        v if v == (SDL_KeyCode::SDLK_ESCAPE as i32) => Some("ESCAPE".into()),
        v if v == (SDL_KeyCode::SDLK_SPACE as i32) => Some("SPACE".into()),
        v if v == (SDL_KeyCode::SDLK_LSHIFT as i32) => Some("LSHIFT".into()),
        v if v == (SDL_KeyCode::SDLK_RSHIFT as i32) => Some("RSHIFT".into()),
        v if v == (SDL_KeyCode::SDLK_UP as i32) => Some("UP".into()),
        v if v == (SDL_KeyCode::SDLK_DOWN as i32) => Some("DOWN".into()),
        v if v == (SDL_KeyCode::SDLK_RIGHT as i32) => Some("RIGHT".into()),
        v if v == (SDL_KeyCode::SDLK_LEFT as i32) => Some("LEFT".into()),
        v if v == (SDL_KeyCode::SDLK_RIGHT as i32) => Some("RIGHT".into()),
        v if v == (SDL_KeyCode::SDLK_LCTRL as i32) => Some("LCTRL".into()),
        v if v == (SDL_KeyCode::SDLK_RCTRL as i32) => Some("RCTRL".into()),
        _ => Some("NONE".into()),
    }
}
