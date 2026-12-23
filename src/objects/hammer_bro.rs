use sdl2::libc::{rand, srand, time};

use crate::{
    cfg::{CFG, GAME_HEIGHT},
    enums::Direction,
    event::Event,
    map::{Map, MapResource},
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct HammerBro {
    minion: Minion,

    move_direction: bool,
    move_distance: f32,
    next_jump_frame_id: i32,
    /// true: up, false: down
    new_y: bool,
    hammer_id: i32,
    next_hammer_frame_id: i32,
}

impl HammerBro {
    pub fn from(x: i32, y: i32, map: &Map) -> Self {
        let mut minion = Minion::default();
        minion.xy = (x as f32, y as f32 + 18f32);
        minion.hit_box_xy = (32, 48);
        minion.block_id = match map.level_type {
            0 | 4 => 43,
            _ => 45,
        };
        unsafe {
            srand(time(std::ptr::null_mut()) as u32);
        };
        let rand_value = unsafe { rand() };

        Self {
            minion,
            move_direction: true,
            move_distance: 16f32,
            next_hammer_frame_id: 65,
            next_jump_frame_id: rand_value % 175 + 125,
            new_y: true,
            hammer_id: 0,
        }
    }
}

impl LikeMinion for HammerBro {
    fn collision_effect(&mut self) {}

    fn collision_with_another_unit(&mut self) {
        self.minion.collision_with_another_unit();
    }

    fn collision_with_player(
        &mut self,
        top: bool,
        map: &mut Map,
        player: &mut crate::player::Player,
        time_system: &sdl2::TimerSubsystem,
        music_manager: &mut crate::music_manager::MusicManager,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        if player.star_effect || top {
            self.set_minion_state(-2, time_system, player, map, music_manager);
        } else {
            map.player_death(true, false, player, music_manager, event);
        }
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut Map,
        _music_manager: &mut crate::music_manager::MusicManager,
    ) {
        let x_offset = (self.minion.xy.0 + map.x) as i32;
        let y_offset = (self.minion.xy.1 - 18f32) as i32;
        let rotate = match self.minion.move_direction {
            Direction::Left => true,
            Direction::Right => false,
            _ => panic!("hammer bro has wrong direction, neither left nor right"),
        };
        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();
        if self.minion.minion_state != -2 {
            cimg.draw_with_offset_rotate(canvas, x_offset, y_offset, rotate);
        } else {
            cimg.draw_vert(canvas, x_offset, y_offset);
        }
    }

    fn get_power_up(&self) -> bool {
        self.minion.get_power_up()
    }

    fn lock_minion(&mut self, time_system: &sdl2::TimerSubsystem) {
        self.minion.lock_minion(time_system);
    }

    fn minion_death_animation(&mut self) {
        self.minion.minion_death_animation();
    }

    fn minion_physics(&mut self, map: &mut Map, _player: &mut crate::player::Player) {
        if self.minion.jump_state == 1 {
            return;
        }

        let collision_lb = map.check_collision_lb(
            self.minion.xy.0 as i32 + 2,
            self.minion.xy.1 as i32 + 2,
            self.minion.hit_box_xy.1,
            true,
        );
        let collision_rb = map.check_collision_rb(
            self.minion.xy.0 as i32 - 2,
            self.minion.xy.1 as i32 + 2,
            self.minion.hit_box_xy.0,
            self.minion.hit_box_xy.1,
            true,
        );
        if !collision_lb && !collision_rb {
            self.minion.physics_state2(map);
        } else {
            self.minion.jump_state = 0;
        }
    }

    fn points(&mut self, points: i32, map: &mut Map, player: &mut crate::player::Player) {
        self.minion.points(points, map, player);
    }

    fn set_minion_state(
        &mut self,
        minion_state: i32,
        time_system: &sdl2::TimerSubsystem,
        player: &mut crate::player::Player,
        map: &mut Map,
        music_manager: &mut MusicManager,
    ) {
        self.minion
            .set_minion_state(minion_state, time_system, player, map, music_manager);
    }

    fn update(
        &mut self,
        map: &mut Map,
        _music_manager: &mut crate::music_manager::MusicManager,
        _time_system: &sdl2::TimerSubsystem,
        player: &mut crate::player::Player,
        _cfg: &mut CFG,
        map_resource: &mut MapResource,
    ) {
        if self.minion.minion_state == -2 {
            self.minion.minion_death_animation();
            return;
        }

        let x_offset = player.x - map.x + (player.hit_box_x() / 2) as f32;
        let result = x_offset > self.minion.xy.0 + (self.minion.hit_box_xy.0 / 2) as f32;
        self.minion.move_direction = if !result {
            Direction::Left
        } else {
            Direction::Right
        };

        if self.move_distance > 0f32 {
            self.move_distance -= 0.5f32;

            if self.minion.jump_state == 1 {
                self.minion.xy.0 += if self.move_direction { -0.5f32 } else { 0.5f32 };
            }

            if self.move_direction {
                let x = self.minion.xy.0 as i32 - self.minion.move_speed;
                let collision_lb = map.check_collision_lb(
                    x,
                    self.minion.xy.1 as i32 - 2,
                    self.minion.hit_box_xy.1,
                    true,
                );
                let collision_lt = map.check_collision_lt(x, self.minion.xy.1 as i32 + 2, true);
                if !collision_lb && !collision_lt {
                    self.minion.xy.0 -= 0.5f32;
                }
            } else {
                let x = self.minion.xy.0 as i32 + self.minion.move_speed;
                let collision_rb = map.check_collision_rb(
                    x,
                    self.minion.xy.1 as i32 - 2,
                    self.minion.hit_box_xy.0,
                    self.minion.hit_box_xy.1,
                    true,
                );
                let collision_rt = map.check_collision_rt(
                    x,
                    self.minion.xy.1 as i32 + 2,
                    self.minion.hit_box_xy.0,
                    true,
                );
                if !collision_rb && !collision_rt {
                    self.minion.xy.0 += 0.5f32;
                }
            }
        } else {
            self.move_distance = (1 * 32 + 16) as f32;
            self.move_direction = !self.move_direction;
        }

        if self.minion.current_jump_distance > 0f32 {
            if self.new_y {
                self.minion.xy.1 -= 4f32;
                self.minion.current_jump_distance -= 4f32;
            } else {
                if self.minion.jump_distance > 0f32 {
                    self.minion.xy.1 -= 4f32;
                    self.minion.jump_distance -= 4f32;
                } else {
                    self.minion.xy.1 += 4f32;
                    self.minion.current_jump_distance -= 4f32;
                }
            }
        } else if self.next_jump_frame_id < 0 {
            self.minion.current_jump_distance = (4 * 32 + 16) as f32;
            self.minion.jump_distance = 16f32;
            let rand_value = unsafe { rand() };
            self.next_jump_frame_id = rand_value % 295 + 215;
            self.minion.jump_state = 1;
            if self.minion.xy.1 as i32 + self.minion.hit_box_xy.1 < GAME_HEIGHT as i32 - 16 - 4 * 32
            {
                let rand_value = unsafe { rand() };
                self.new_y = rand_value % 3 == 0;
            } else {
                self.new_y = true;
            }
        } else {
            self.next_jump_frame_id -= 1;
            self.minion.jump_state = 2;
        }

        if self.next_hammer_frame_id < 15 {
            self.minion.block_id = match map.level_type {
                0 | 4 => 44,
                _ => 46,
            };
        } else {
            self.minion.block_id = match map.level_type {
                0 | 4 => 43,
                _ => 45,
            };
        }

        if self.next_hammer_frame_id < 0 {
            let rand_value = unsafe { rand() };
            self.next_hammer_frame_id = rand_value % 95 + 95;
            let direction = if !self.move_direction {
                Direction::Left
            } else {
                Direction::Right
            };
            map.add_hammer(
                self.minion.xy.0 as i32 + self.minion.hit_box_xy.0 / 2,
                self.minion.xy.1 as i32 - 18,
                direction,
                map_resource,
            );

            let rand_value = unsafe { rand() };
            if self.hammer_id < 2 - rand_value % 2 {
                self.hammer_id += 1;
                self.next_hammer_frame_id /= 4;
            } else {
                self.hammer_id = 0;
            }
        } else {
            self.next_hammer_frame_id -= 1;
        }
    }

    fn update_minion(&mut self, map: &mut Map, player: &mut crate::player::Player) -> bool {
        self.minion.update_minion(map, player)
    }

    fn update_x(&mut self, map: &mut Map, music_manager: &mut crate::music_manager::MusicManager) {
        self.minion.update_x(map, music_manager);
    }

    fn update_y(&mut self, val: i32, map: &mut Map) {
        self.minion.update_y(val, map);
    }

    fn get_block_id(&self) -> i32 {
        self.minion.get_block_id()
    }

    fn collise_only_with_player(&self) -> bool {
        self.minion.collision_only_with_player
    }

    fn get_dead_time(&self) -> i32 {
        self.minion.dead_time
    }

    fn get_hit_box(&self) -> (i32, i32) {
        self.minion.hit_box_xy
    }

    fn get_kill_other_units(&self) -> bool {
        self.minion.kill_other_units
    }

    fn get_minion_spawned(&self) -> bool {
        self.minion.minion_spawned
    }

    fn get_move_speed(&self) -> i32 {
        self.minion.move_speed
    }

    fn get_xy(&self) -> (f32, f32) {
        self.minion.xy
    }

    fn set_on_another_minion(&mut self, val: bool) {
        self.minion.on_another_minion = val;
    }

    fn get_minion_state(&self) -> i32 {
        self.minion.minion_state
    }

    fn get_move_direction(&self) -> Direction {
        self.minion.move_direction
    }

    fn set_move_direction(&mut self, move_direction: Direction) {
        self.minion.move_direction = move_direction;
    }
}

impl Into<Box<dyn LikeMinion>> for HammerBro {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
