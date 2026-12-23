use sdl2::{render::Canvas, video::Window};

use crate::{cfg::GAME_HEIGHT, cimg::CIMG, map::Map, text::Text};

pub struct Flag {
    pub xy: (i32, i32),
    pub block_id: i32,
    y_text_pos: i32,
    points: i32,
    castle_flag_extra_x: i32,
    castle_flag_y: i32,
}

impl Flag {
    pub fn from(x: i32, y: i32, map: &Map) -> Self {
        Flag {
            xy: (x, y),
            block_id: match map.level_type {
                3 | 4 => 168,
                _ => 42,
            },
            y_text_pos: GAME_HEIGHT as i32 - 3 * 32,
            points: -1,
            castle_flag_extra_x: 0,
            castle_flag_y: 0,
        }
    }

    pub fn update(&mut self) {
        self.xy.1 += 4;
        self.y_text_pos -= 4;
    }

    pub fn update_castle_flag(&mut self) {
        self.castle_flag_y += if self.castle_flag_y <= 56 { 2 } else { 0 };
    }

    pub fn draw(&self, map: &mut Map, canvas: &mut Canvas<Window>, text: &mut Text) {
        let map_x = map.x as i32;
        map.get_block_mut(self.block_id)
            .borrow_sprite_mut()
            .get_current_texture()
            .draw_with_offset(canvas, self.xy.0 + map_x, self.xy.1);

        if self.points > 0 {
            text.draw(
                canvas,
                format!("{}", self.points),
                map_x + self.xy.0 + 42,
                self.y_text_pos - 22,
                8,
            );
        }
    }

    pub fn draw_castle_flag(&self, canvas: &mut Canvas<Window>, map: &mut Map, block_id: i32) {
        let x_offset = self.xy.0 + map.x as i32 + self.castle_flag_extra_x + 7 * 32 - 14;
        let y_offset = GAME_HEIGHT as i32 + 14 - 6 * 32 - self.castle_flag_y;
        let cimg = map.block[block_id as usize]
            .borrow_sprite_mut()
            .get_current_texture();
        cimg.draw_with_offset(canvas, x_offset, y_offset);
    }

    pub fn set_points(&mut self, val: i32) {
        self.points = val;
    }

    pub fn set_castle_flag_extra_x(&mut self, val: i32) {
        self.castle_flag_extra_x = val;
    }
}
