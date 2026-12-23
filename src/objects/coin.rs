use sdl2::{render::Canvas, video::Window};

use crate::map::Map;

/// 金币
pub struct Coin {
    pub xy: (i32, i32),
    left: i32,
    pub sprite_id: i32,
    step_id: i32,
    top: bool,
    pub delete: bool,
}

impl Coin {
    pub fn from(xy: (i32, i32)) -> Self {
        Coin {
            xy,
            left: 80,
            sprite_id: 0,
            step_id: 0,
            top: true,
            delete: false,
        }
    }

    pub fn update(&mut self) {
        if self.left > 0 {
            self.left -= 5;
            self.xy.1 += if self.top { -5 } else { 5 };
            self.step_id += 1;

            if self.step_id > 2 {
                self.step_id = 0;
                self.sprite_id += 1;
                if self.sprite_id > 3 {
                    self.sprite_id = 0;
                }
            }
        } else if self.top {
            self.left = 80;
            self.top = false;
        } else {
            self.delete = true;
        }
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>, map: &mut Map) {
        map.block[50]
            .borrow_sprite_mut()
            .get_texture_by_id(self.sprite_id)
            .draw_with_offset(canvas, self.xy.0 + map.x as i32, self.xy.1);
    }
}
