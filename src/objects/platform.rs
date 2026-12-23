use std::panic;

use sdl2::{render::Canvas, video::Window};

use crate::{
    cfg::GAME_HEIGHT,
    enums::{Direction, PlatformState},
    map::{Map, MapResource},
};

pub struct Platform {
    x_start: i32,
    x_end: i32,
    y_start: i32,
    y_end: i32,
    pub xy: (f32, f32),
    direction: Direction,
    pub size: i32,
    on: bool,
    pub seesaw_platform_id: i32,
    pub state: PlatformState,
}

impl Default for Platform {
    fn default() -> Self {
        Self {
            x_start: 0,
            x_end: 0,
            y_start: 0,
            y_end: 0,
            xy: (0f32, 0f32),
            direction: Direction::Left,
            size: 0,
            on: false,
            seesaw_platform_id: 0,
            state: PlatformState::Bonus,
        }
    }
}

impl Platform {
    pub fn from(
        size: i32,
        state: PlatformState,
        x_start: i32,
        x_end: i32,
        y_start: i32,
        y_end: i32,
        x: f32,
        y: f32,
        direction: Direction,
        seesaw_platform_id: i32,
    ) -> Self {
        let mut p = Platform {
            x_start,
            x_end,
            y_start,
            y_end,
            xy: (x, y),
            direction,
            size,
            on: false,
            seesaw_platform_id,
            state,
        };

        match state {
            PlatformState::Seesaw => {
                p.x_start = y as i32;
            }
            _ => {}
        };

        p
    }

    pub fn from_default_seesaw_id(
        size: i32,
        state: PlatformState,
        x_start: i32,
        x_end: i32,
        y_start: i32,
        y_end: i32,
        x: f32,
        y: f32,
        direction: Direction,
    ) -> Self {
        Platform::from(
            size, state, x_start, x_end, y_start, y_end, x, y, direction, 0,
        )
    }

    pub fn update(&mut self) {
        match self.state {
            PlatformState::Bottom => {
                if self.xy.1 > self.y_end as f32 {
                    self.xy.1 = self.y_start as f32;
                } else {
                    self.xy.1 += 2f32;
                }
            }
            PlatformState::Top => {
                if self.xy.1 < self.y_start as f32 {
                    self.xy.1 = self.y_end as f32;
                } else {
                    self.xy.1 -= 2f32;
                }
            }
            PlatformState::TopBottom => match self.direction {
                Direction::Top => {
                    // 向上运动
                    if self.xy.1 < self.y_start as f32 {
                        self.direction = Direction::Bottom;
                    } else if self.xy.1 < self.y_start as f32 + 32f32 {
                        self.xy.1 -= 1f32;
                    } else {
                        self.xy.1 -= 2f32;
                    }
                }
                Direction::Bottom => {
                    // 向下运动
                    if self.xy.1 > self.y_end as f32 {
                        self.direction = Direction::Top;
                    } else if self.xy.1 > self.y_end as f32 - 32f32 {
                        self.xy.1 += 1f32;
                    } else {
                        self.xy.1 += 2f32;
                    }
                }
                _ => panic!("platform has wrong moving vertical direction"),
            },
            PlatformState::RightLeft => match self.direction {
                Direction::Left => {
                    // 向左运动
                    if self.xy.0 < self.x_start as f32 {
                        self.direction = Direction::Right;
                    } else if self.xy.0 < self.x_start as f32 + 16f32
                        || self.xy.0 > self.x_end as f32 - 16f32
                    {
                        self.xy.0 -= 0.5f32;
                    } else {
                        self.xy.0 -= 1f32;
                    }
                }
                Direction::Right => {
                    // 向右运动
                    if self.xy.0 > self.x_end as f32 {
                        self.direction = Direction::Left;
                    } else if self.xy.0 < self.x_start as f32 + 16f32
                        || self.xy.0 > self.x_end as f32 - 16f32
                    {
                        self.xy.0 += 0.5f32;
                    } else {
                        self.xy.0 += 1f32;
                    }
                }
                _ => panic!("platform has wrong moving horizontal direction"),
            },
            PlatformState::Bonus => {
                if self.xy.0 > self.x_end as f32 {
                    self.size = 0;
                } else if self.on {
                    self.xy.0 += 3f32;
                }
            }
            PlatformState::Falling => {}
            PlatformState::Seesaw => {}
            PlatformState::FallingSeesaw => {
                if self.xy.1 < GAME_HEIGHT as f32 + 32f32 {
                    self.xy.1 += 4f32;
                }
            }
        };
    }

    pub fn draw(&mut self, canvas: &mut Canvas<Window>, map: &mut Map) {
        match self.state {
            PlatformState::Seesaw | PlatformState::FallingSeesaw => {
                let end_value = (self.x_start - self.y_end) / 16 + 2;
                for i in 1..end_value {
                    let y_offset = self.x_start - 16 * i;
                    let mut x_offset = self.x_end + map.x as i32 + self.size * 8 / 2 + 16;
                    x_offset -= if self.size / 2 % 2 == 0 { 8 } else { 0 };

                    let block_id = if map.current_level_id == 22 { 165 } else { 135 };
                    map.get_block_mut(block_id)
                        .borrow_sprite_mut()
                        .get_current_texture()
                        .draw_with_offset(canvas, x_offset, y_offset);
                }
            }
            _ => {}
        };

        let map_x_pos = map.x as i32;
        let block_id = match self.state {
            PlatformState::Bonus => 126,
            _ => 74,
        };
        let block = map.get_block_mut(block_id);
        let y_offset = self.xy.1 as i32;
        for i in 0..self.size {
            let x_offset = self.xy.0 as i32 + i * 16 + map_x_pos;
            block.draw(canvas, x_offset, y_offset);
        }
    }

    pub fn get_move_x(&self) -> f32 {
        let x_in_range =
            self.xy.0 < self.x_start as f32 + 16f32 || self.xy.0 > self.x_end as f32 - 16f32;
        match self.state {
            PlatformState::RightLeft => match self.direction {
                Direction::Left => {
                    if x_in_range {
                        -0.5f32
                    } else {
                        -1f32
                    }
                }
                Direction::Right => {
                    if x_in_range {
                        0.5f32
                    } else {
                        1f32
                    }
                }
                _ => panic!("platform has wrong direction, neither right nor left"),
            },
            PlatformState::Bonus => 3f32,
            _ => 0f32,
        }
    }

    pub fn get_move_y(&self) -> i32 {
        match self.state {
            PlatformState::Bottom => 2,
            PlatformState::Top => -2,
            PlatformState::TopBottom => match self.direction {
                Direction::Top => {
                    if self.xy.1 < self.y_start as f32 + 32f32 {
                        -1
                    } else {
                        -2
                    }
                }
                Direction::Bottom => {
                    if self.xy.1 > self.y_end as f32 - 32f32 {
                        1
                    } else {
                        2
                    }
                }
                _ => panic!("platform has wrong direction, neither top nor bottom"),
            },
            PlatformState::Falling => 2,
            PlatformState::Seesaw => 2,
            PlatformState::FallingSeesaw => 4,
            _ => 0,
        }
    }

    pub fn move_y(&mut self, seesaw_platform: &mut Self, map_resource: &mut MapResource) {
        match self.state {
            PlatformState::Falling => {
                self.xy.1 += 2f32;
            }
            PlatformState::Seesaw => {
                self.xy.1 += 2f32;
                self.x_start = self.xy.1 as i32;
                seesaw_platform.move_y_reverse(map_resource);
                if self.xy.1 < self.y_end as f32 {
                    self.state = PlatformState::FallingSeesaw;
                    seesaw_platform.set_state(PlatformState::FallingSeesaw);
                }
            }
            _ => {}
        };
    }

    pub fn move_y_reverse(&mut self, map_resource: &mut MapResource) {
        match self.state {
            PlatformState::Seesaw => {
                self.xy.1 -= 2f32;
                self.x_start = self.xy.1 as i32;
                if self.xy.1 < self.y_end as f32 {
                    self.state = PlatformState::FallingSeesaw;
                    map_resource
                        .get_platform_mut(self.seesaw_platform_id)
                        .set_state(PlatformState::FallingSeesaw);
                }
            }
            _ => {}
        }
    }

    pub fn get_x(&self) -> i32 {
        self.xy.0 as i32
    }

    pub fn get_y(&self) -> i32 {
        self.xy.1 as i32
    }

    pub fn set_state(&mut self, state: PlatformState) {
        self.state = state;
    }

    pub fn turn_on(&mut self) {
        self.on = true;
    }
}
