use sdl2::{render::Canvas, video::Window};

use crate::{cfg::GAME_HEIGHT, cimg::CIMG};

pub struct Bubble {
    x: i32,
    y: i32,
    pub destroy: bool,
    pub block_id: i32,
}

impl Bubble {
    pub fn from(x: i32, y: i32) -> Self {
        Bubble {
            x,
            y,
            destroy: false,
            block_id: 96,
        }
    }

    pub fn update(&mut self) {
        if self.y < (GAME_HEIGHT as i32) - 12 * 32 - 8 {
            self.destroy = true;
        } else {
            self.y -= 1;
        }
    }

    pub fn draw(&self, cimg: &mut CIMG, canvas: &mut Canvas<Window>, map_x_pos: i32) {
        cimg.draw_with_offset(canvas, map_x_pos, self.y);
    }
}
