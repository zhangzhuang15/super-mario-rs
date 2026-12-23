use sdl2::{render::Canvas, video::Window};

use crate::{cfg::GAME_HEIGHT, enums::DebrisState, map::Map};

pub struct BlockDebris {
    pub debris_state: DebrisState,
    frame_id: i32,
    speed_x: f32,
    speed_y: f32,
    position_xy_l: (i32, i32),
    position_xy_r: (i32, i32),
    position_xy_l2: (i32, i32),
    position_xy_r2: (i32, i32),
    rotate: bool,
}

impl BlockDebris {
    pub fn from(x: i32, y: i32) -> Self {
        Self {
            debris_state: DebrisState::Animation,
            frame_id: 0,
            speed_x: 2.15f32,
            speed_y: 1f32,
            position_xy_l: (x, y),
            position_xy_r: (x + 16, y),
            position_xy_l2: (x, y + 16),
            position_xy_r2: (x + 16, y + 16),
            rotate: false,
        }
    }

    pub fn update(&mut self) {
        self.frame_id += 1;

        if self.frame_id > 4 {
            self.rotate = !self.rotate;
            self.frame_id = 0;
        }

        let speed_x = self.speed_x;
        let speed_y = self.speed_y;

        let val = match speed_y {
            v if v < 2.5f32 => -3f32,
            v if v >= 2.5f32 && v < 3f32 => -1.5f32,
            v if v >= 3f32 && v < 3.5f32 => 1.5f32,
            _ => 3f32,
        };

        self.position_xy_l.0 -= speed_x as i32;
        self.position_xy_l.1 += (speed_y - 3f32 + val) as i32;

        self.position_xy_r.0 += speed_x as i32;
        self.position_xy_r.1 += (speed_y - 3f32 + val) as i32;

        let val = match speed_y {
            v if v < 1.3f32 => -3f32,
            v if v >= 1.3f32 && v < 1.5f32 => -1f32,
            v if v >= 1.5f32 && v < 1.8f32 => 1f32,
            _ => 3f32,
        };

        self.position_xy_l2.0 -= (speed_x - 1.1f32) as i32;
        self.position_xy_l2.1 += (speed_y - 1.5f32 + val) as i32;

        self.position_xy_r2.0 += (speed_x - 1.1f32) as i32;
        self.position_xy_r2.1 += (speed_y - 1.5f32 + val) as i32;

        self.speed_y *= 1.09f32;
        self.speed_x *= 1.005f32;

        if self.position_xy_l.1 >= GAME_HEIGHT as i32 {
            self.debris_state = DebrisState::Delete;
        }
    }

    pub fn draw(&mut self, canvas: &mut Canvas<Window>, map: &mut Map) {
        let block_id = match map.level_type {
            0 | 4 => 64,
            1 => 65,
            _ => 66,
        };

        let rotate = self.rotate;
        let map_x = map.x as i32;

        let (lx, ly) = self.position_xy_l;
        map.get_block_mut(block_id)
            .draw_with_rotate(canvas, lx + map_x, ly, rotate);

        let (rx, ry) = self.position_xy_r;
        map.get_block_mut(block_id)
            .draw_with_rotate(canvas, rx + map_x, ry, rotate);

        let (l2x, l2y) = self.position_xy_l2;
        map.get_block_mut(block_id)
            .draw_with_rotate(canvas, l2x + map_x, l2y, rotate);

        let (r2x, r2y) = self.position_xy_r2;
        map.get_block_mut(block_id)
            .draw_with_rotate(canvas, r2x + map_x, r2y, rotate);
    }
}
