use sdl2::{render::Canvas, video::Window};

use crate::{map::Map, text::Text};

pub struct Points {
    pub xy: (i32, i32),
    pub y_left: i32,
    pub width: i32,
    pub height: i32,
    pub deleted: bool,
    text: String,
}

impl Points {
    pub fn from(xy: (i32, i32), text: String) -> Self {
        Points {
            xy,
            text,
            y_left: 96,
            width: 8,
            height: 16,
            deleted: false,
        }
    }

    pub fn from_wh(xy: (i32, i32), text: String, width: i32, height: i32) -> Self {
        Points {
            xy,
            text,
            width,
            height,
            y_left: 96,
            deleted: false,
        }
    }

    pub fn update(&mut self) {
        if self.y_left > 0 {
            self.xy.1 -= 2;
            self.y_left -= 2;
        } else {
            self.deleted = true;
        }
    }

    pub fn draw(&mut self, canvas: &mut Canvas<Window>, text: &mut Text, map_x: i32) {
        text.draw_with_size(
            canvas,
            self.text.clone(),
            self.xy.0 + map_x,
            self.xy.1,
            self.width,
            self.height,
        );
    }
}
