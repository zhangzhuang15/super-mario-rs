use sdl2::libc::{rand, srand, time};

use crate::{
    cfg::{CFG, GAME_HEIGHT},
    enums::Direction,
    event::Event,
    map::MapResource,
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct Cheep {
    minion: Minion,

    move_y: bool,
    move_y_direction: bool,
}

impl Cheep {
    pub fn from(
        x: i32,
        y: i32,
        minion_type: i32,
        move_speed: i32,
        move_direction: Direction,
    ) -> Self {
        unsafe {
            srand(time(std::ptr::null_mut()) as u32);
        };
        let rand_value = unsafe { rand() };

        let mut minion = Minion::default();
        minion.xy = (x as f32, (y + rand_value % 16) as f32);
        minion.hit_box_xy = (30, 28);
        minion.move_direction = Direction::Right;
        minion.collision_only_with_player = true;

        let mut move_y_direction = false;
        match minion_type {
            1 => {
                minion.minion_state = 1;
                minion.move_speed = 2;
                minion.block_id = 31;
            }
            0 => {
                minion.minion_state = 0;
                minion.move_speed = 1;
                minion.block_id = 30;
            }
            _ => {
                minion.minion_state = minion_type;
                minion.move_speed = move_speed;
                minion.block_id = 31;
                minion.move_direction = move_direction;
                minion.hit_box_xy.1 = 20;
                let rand_value = unsafe { rand() };
                minion.jump_distance = 11f32 * 32.0f32 + (rand_value % 80) as f32;
                move_y_direction = true;
            }
        };

        Self {
            minion,
            move_y: false,
            move_y_direction,
        }
    }
}

impl LikeMinion for Cheep {
    fn collision_effect(&mut self) {
        self.minion.collision_effect();
    }

    fn collision_with_another_unit(&mut self) {
        self.minion.collision_with_another_unit();
    }

    fn collision_with_player(
        &mut self,
        top: bool,
        map: &mut crate::map::Map,
        player: &mut crate::player::Player,
        time_system: &sdl2::TimerSubsystem,
        music_manager: &mut crate::music_manager::MusicManager,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        if self.minion.minion_state > 1 && top {
            self.set_minion_state(-2, time_system, player, map, music_manager);
            self.minion.minion_state = -2;
            self.move_y_direction = false;
            self.minion.jump_distance = GAME_HEIGHT as f32 - self.minion.xy.1;
        } else {
            map.player_death(true, false, player, music_manager, event);
        }
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut crate::map::Map,
        _music_manager: &mut crate::music_manager::MusicManager,
    ) {
        let x_offset = (self.minion.xy.0 + map.x) as i32;
        let y_offset = self.minion.xy.1 as i32;
        let rotate = match self.minion.move_direction {
            Direction::Left => true,
            Direction::Right => false,
            _ => panic!("cheep has wrong direction, neither left nor right"),
        };
        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();
        if self.minion.minion_state == -2 {
            cimg.draw_vert(canvas, x_offset, y_offset + 2);
        } else {
            cimg.draw_with_offset_rotate(canvas, x_offset, y_offset, rotate);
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

    fn minion_physics(&mut self, _map: &mut crate::map::Map, _player: &mut crate::player::Player) {}

    fn points(
        &mut self,
        points: i32,
        map: &mut crate::map::Map,
        player: &mut crate::player::Player,
    ) {
        self.minion.points(points, map, player);
    }

    fn set_minion_state(
        &mut self,
        minion_state: i32,
        time_system: &sdl2::TimerSubsystem,
        player: &mut crate::player::Player,
        map: &mut crate::map::Map,
        music_manager: &mut MusicManager,
    ) {
        self.minion
            .set_minion_state(minion_state, time_system, player, map, music_manager);
    }

    fn update(
        &mut self,
        _map: &mut crate::map::Map,
        _music_manager: &mut crate::music_manager::MusicManager,
        _time_system: &sdl2::TimerSubsystem,
        _player: &mut crate::player::Player,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        match self.minion.minion_state {
            0 | 1 => {
                if self.minion.xy.0 + (self.minion.hit_box_xy.0 as f32) < 0f32 {
                    self.minion.minion_state = -1;
                } else {
                    self.minion.xy.0 -= (self.minion.move_speed as f32) / 2f32;
                }

                if self.move_y {
                    if self.move_y_direction {
                        if self.minion.jump_distance > 0f32 {
                            if self.minion.xy.1 > (GAME_HEIGHT - 12 * 32 + 8) as f32 {
                                self.minion.xy.1 -= 0.25f32;
                            }
                            self.minion.jump_distance -= 1f32;
                        } else {
                            let rand_value = unsafe { rand() };
                            self.minion.jump_distance = (80 * 4 + (rand_value % 32) * 4) as f32;
                            self.move_y_direction = !self.move_y_direction;
                        }
                    } else {
                        if self.minion.jump_distance > 0f32 {
                            self.minion.xy.1 += 0.25f32;
                            self.minion.jump_distance -= 1f32;
                        } else {
                            let rand_value = unsafe { rand() };
                            self.minion.jump_distance = (80 * 4 + (rand_value % 32) * 4) as f32;
                            self.move_y_direction = !self.move_y_direction;
                        }
                    }
                } else {
                    let rand_value = unsafe { rand() };
                    self.move_y = rand_value % 218 == 0;
                    if self.move_y {
                        let rand_value = unsafe { rand() };
                        self.minion.jump_distance = (rand_value % 96) as f32;
                        let rand_value = unsafe { rand() };
                        self.move_y_direction = rand_value % 2 == 0;
                    }
                }
            }
            _ => {
                if self.minion.xy.0 + (self.minion.hit_box_xy.0 as f32) < 0f32 {
                    self.minion.minion_state = -1;
                } else {
                    self.minion.xy.0 += match self.minion.move_direction {
                        Direction::Left => (self.minion.move_speed as f32) / 4f32,
                        Direction::Right => -(self.minion.move_speed as f32) / 4f32,
                        _ => panic!("cheep has wrong direction, neither left nor right"),
                    };
                }

                if self.move_y_direction {
                    let (v1, v2) = match self.minion.jump_distance {
                        val if val > 320f32 => (8f32, 8f32),
                        val if val > (9 * 32) as f32 => (7.5f32, 7.5f32),
                        val if val > (8 * 32) as f32 => (7f32, 7f32),
                        val if val > (6 * 32) as f32 => (6.5f32, 6.5f32),
                        val if val > (5 * 32) as f32 => (5.5f32, 5.5f32),
                        val if val > (4 * 32) as f32 => (4.5f32, 4.5f32),
                        val if val > (2 * 32) as f32 => (3.5f32, 3.5f32),
                        val if val > 0f32 => (2.5f32, 2.5f32),
                        _ => {
                            self.move_y_direction = !self.move_y_direction;
                            self.minion.jump_distance = (13 * 32) as f32;
                            (0f32, 0f32)
                        }
                    };
                    self.minion.xy.1 -= v1;
                    self.minion.jump_distance -= v2;
                } else {
                    let (v1, v2) = match self.minion.jump_distance {
                        val if val > (11 * 32) as f32 => (2.5f32, 2.5f32),
                        val if val > (9 * 32) as f32 => (3.5f32, 3.5f32),
                        val if val > (8 * 32) as f32 => (4.5f32, 4.5f32),
                        val if val > (7 * 32) as f32 => (5.5f32, 5.5f32),
                        val if val > (6 * 32) as f32 => (6.5f32, 6.5f32),
                        val if val > (4 * 32) as f32 => (7f32, 7f32),
                        val if val > (3 * 32) as f32 => (7.5f32, 7.5f32),
                        _ => (8f32, 8f32),
                    };
                    self.minion.xy.1 += v1;
                    self.minion.jump_distance -= v2;

                    if self.minion.xy.1 > GAME_HEIGHT as f32 {
                        self.minion.minion_state = -1;
                    }
                }
            }
        };
    }

    fn update_minion(
        &mut self,
        map: &mut crate::map::Map,
        player: &mut crate::player::Player,
    ) -> bool {
        self.minion.update_minion(map, player)
    }

    fn update_x(
        &mut self,
        map: &mut crate::map::Map,
        music_manager: &mut crate::music_manager::MusicManager,
    ) {
        self.minion.update_x(map, music_manager);
    }

    fn update_y(&mut self, val: i32, map: &mut crate::map::Map) {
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

impl Into<Box<dyn LikeMinion>> for Cheep {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
