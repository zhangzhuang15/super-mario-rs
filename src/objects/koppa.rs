use sdl2::TimerSubsystem;

use crate::{
    cfg::{CFG, GAME_HEIGHT},
    enums::{ChunkState, Direction},
    event::Event,
    map::{Map, MapResource},
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
    player::Player,
};

/// 乌龟
pub struct Koppa {
    distance: i32,
    fly_direction: Direction,
    minion: Minion,
}

impl Koppa {
    pub fn from(
        x: i32,
        y: i32,
        minion_state: i32,
        move_direction: Direction,
        block_id: i32,
    ) -> Self {
        let mut minion = Minion::default();
        minion.xy = (x as f32, y as f32);
        minion.minion_state = minion_state;
        minion.block_id = block_id;
        minion.move_speed = 1;
        minion.move_direction = move_direction;

        minion.hit_box_xy = match minion_state {
            2 => {
                minion.move_speed = 0;
                minion.kill_other_units = true;
                (32, 28)
            }
            3 => {
                minion.move_direction = Direction::Left;
                (32, 32)
            }
            _ => (32, 32),
        };

        Koppa {
            distance: 7 * 32,
            fly_direction: move_direction,
            minion,
        }
    }

    pub fn set_minion(&mut self) {
        self.minion.block_id = match self.minion.block_id {
            7 => 4,
            14 => 12,
            17 => 15,
            4 => 5,
            12 => 13,
            15 => 16,
            _ => self.minion.block_id,
        };

        let (hit_box_xy, move_speed, kill_other_units) = match self.minion.minion_state {
            0 | 1 | 3 => (
                (32, 32),
                self.minion.move_speed,
                self.minion.kill_other_units,
            ),
            2 => ((32, 28), 0, true),
            _ => (
                self.minion.hit_box_xy.clone(),
                self.minion.move_speed,
                self.minion.kill_other_units,
            ),
        };
        self.minion.hit_box_xy = hit_box_xy;
        self.minion.move_speed = move_speed;
        self.minion.kill_other_units = kill_other_units;
    }
}

impl LikeMinion for Koppa {
    fn collision_effect(&mut self) {
        if self.minion.minion_state != 2 && self.minion.move_speed != 0 {
            self.minion.move_direction = match self.minion.move_direction {
                Direction::Left => Direction::Right,
                Direction::Right => Direction::Left,
                _ => panic!("Koppa has wrong direction, neither Left nor right"),
            }
        }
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
        if player.star_effect {
            self.set_minion_state(-2, time_system, player, map, music_manager);
            return;
        }

        if top {
            match self.minion.minion_state {
                0 | 3 => {
                    self.minion.minion_state = 1;
                    self.set_minion();
                    player.reset_jump();
                    player.start_jump(1, map, music_manager, time_system);
                    player.set_y(player.y - 4f32);
                    self.points(100, map, player);
                    music_manager.play_chunk(ChunkState::STOMP);
                }
                1 => {
                    self.minion.minion_state = 2;
                    self.set_minion();
                    player.reset_jump();
                    player.start_jump(1, map, music_manager, time_system);
                    player.set_y(player.y - 4f32);
                    self.points(100, map, player);
                    music_manager.play_chunk(ChunkState::STOMP);
                }
                _ => {
                    if self.minion.move_speed > 0 {
                        self.minion.move_speed = 0;
                    } else {
                        let left_edge = (self.minion.xy.0 + self.minion.hit_box_xy.0 as f32) / 2f32;
                        let left_edge_max_value =
                            (player.x - map.x + player.hit_box_x() as f32) / 2f32;
                        self.minion.move_direction = if left_edge < left_edge_max_value {
                            Direction::Left
                        } else {
                            Direction::Right
                        };
                        self.minion.move_speed = 6;
                    }

                    player.set_y(player.y - 4f32);
                    player.reset_jump();
                    player.start_jump(1, map, music_manager, time_system);
                    self.points(100, map, player);
                    music_manager.play_chunk(ChunkState::STOMP);
                }
            };
            return;
        }

        if self.minion.minion_state == 2 {
            if self.minion.move_speed == 0 {
                let left_edge = (self.minion.xy.0 + self.minion.hit_box_xy.0 as f32) / 2f32;
                let left_edge_max_value = player.x - map.x + (player.hit_box_x() / 2) as f32;
                self.minion.move_direction = match left_edge < left_edge_max_value {
                    true => {
                        self.minion.xy.0 -= (player.move_speed + 1) as f32;
                        Direction::Left
                    }
                    false => {
                        self.minion.xy.0 += (player.move_speed + 1) as f32;
                        Direction::Right
                    }
                };
                self.minion.move_speed = 6;
                music_manager.play_chunk(ChunkState::STOMP);
                return;
            }
        }

        map.player_death(true, false, player, music_manager, event);
    }

    fn get_power_up(&self) -> bool {
        self.minion.get_power_up()
    }

    fn lock_minion(&mut self, time_system: &TimerSubsystem) {
        self.minion.lock_minion(time_system);
    }

    fn minion_death_animation(&mut self) {
        self.minion.minion_death_animation();
    }

    fn minion_physics(&mut self, map: &mut crate::map::Map, _player: &mut Player) {
        if self.minion.minion_state == 3 {
            match self.fly_direction {
                Direction::Left => {
                    if self.distance > 0 {
                        self.distance -= 2;
                        self.minion.xy.1 -= 2f32;
                    } else {
                        self.distance = 7 * 32;
                        self.fly_direction = Direction::Right;
                    }
                }
                Direction::Right => {
                    if self.distance > 0 {
                        self.distance -= 2;
                        self.minion.xy.1 += 2f32;
                    } else {
                        self.distance = 7 * 32;
                        self.fly_direction = Direction::Left;
                    }
                }
                _ => {}
            }
            return;
        }

        if self.minion.jump_state == 1 {
            if self.minion.minion_state == 0 {
                self.update_y(-2, map);
                self.minion.current_jump_distance += 2f32;

                if self.minion.jump_distance <= self.minion.current_jump_distance {
                    self.minion.jump_state = 2;
                }
            } else {
                self.minion.physics_state1(map);
            }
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

        if !collision_lb && !collision_rb && !self.minion.on_another_minion {
            if self.minion.minion_state == 0 {
                self.update_y(2, map);
                self.minion.jump_state = 2;
                if self.minion.xy.1 >= GAME_HEIGHT as f32 {
                    self.minion.minion_state = -1;
                }
            } else {
                self.minion.physics_state2(map);
            }
        } else {
            self.minion.jump_state = 0;
            self.minion.on_another_minion = false;
        }
    }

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
        player: &mut Player,
        map: &mut Map,
        music_manager: &mut MusicManager,
    ) {
        self.minion.minion_state = minion_state;

        if minion_state == 3 {
            self.minion.dead_time = time_system.ticks() as i32;
        }

        self.minion
            .set_minion_state(minion_state, time_system, player, map, music_manager);
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut crate::map::Map,
        _music_manager: &mut crate::music_manager::MusicManager,
    ) {
        let map_x = map.x;
        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();

        if self.minion.minion_state != -2 {
            let rotate = match self.minion.move_direction {
                Direction::Left => false,
                Direction::Right => true,
                _ => panic!("koppa has wrong direction, neither Left nor Right"),
            };
            let x_offset = self.minion.xy.0 as i32 + map_x as i32;
            let y_offset = self.minion.xy.1 as i32
                + (if self.minion.minion_state <= 1 {
                    -14
                } else {
                    2
                });
            cimg.draw_with_offset_rotate(canvas, x_offset, y_offset, rotate);
            return;
        }

        let x_offset = self.minion.xy.0 as i32 + map_x as i32;
        let y_offset = self.minion.xy.1 as i32 + 2;
        cimg.draw_vert(canvas, x_offset, y_offset);
    }

    fn update(
        &mut self,
        map: &mut crate::map::Map,
        music_manager: &mut crate::music_manager::MusicManager,
        time_system: &sdl2::TimerSubsystem,
        _player: &mut Player,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        match self.minion.minion_state {
            0 => {
                self.update_x(map, music_manager);
                if self.minion.jump_state == 0 {
                    self.minion.start_jump(1);
                }
            }
            1 | 2 => {
                self.update_x(map, music_manager);
            }
            -2 => {
                self.minion.minion_death_animation();
            }
            minion_state if minion_state != 3 => {
                let now = time_system.ticks();
                if now - 500 >= self.minion.dead_time as u32 {
                    self.minion.minion_state = -1;
                }
            }
            _ => {}
        };
    }

    fn update_minion(&mut self, map: &mut crate::map::Map, player: &mut Player) -> bool {
        self.minion.update_minion(map, player)
    }

    fn update_x(
        &mut self,
        map: &mut crate::map::Map,
        _music_manager: &mut crate::music_manager::MusicManager,
    ) {
        match self.minion.move_direction {
            Direction::Left => {
                let collision_lb = map.check_collision_lb(
                    self.minion.xy.0 as i32 - self.minion.move_speed,
                    self.minion.xy.1 as i32 - 2,
                    self.minion.hit_box_xy.1,
                    true,
                );
                let collision_lt = map.check_collision_lt(
                    self.minion.xy.0 as i32 - self.minion.move_speed,
                    self.minion.xy.1 as i32 + 2,
                    true,
                );
                if collision_lb || collision_lt {
                    self.minion.move_direction = Direction::Right;
                } else {
                    let collision_lb = map.check_collision_lb(
                        self.minion.xy.0 as i32 + self.minion.hit_box_xy.0 / 2,
                        self.minion.xy.1 as i32,
                        self.minion.hit_box_xy.1 + 2,
                        false,
                    );
                    let collision_rb = map.check_collision_rb(
                        self.minion.xy.0 as i32 + self.minion.hit_box_xy.0 / 2,
                        self.minion.xy.1 as i32,
                        self.minion.hit_box_xy.0,
                        self.minion.hit_box_xy.1 + 2,
                        false,
                    );
                    if self.minion.minion_state == 1
                        && self.minion.block_id != 4
                        && !collision_lb
                        && collision_rb
                    {
                        self.minion.move_direction = Direction::Right;
                        self.minion.xy.0 += self.minion.move_speed as f32;
                    } else {
                        self.minion.xy.0 -= self.minion.move_speed as f32;
                    }
                }
            }
            Direction::Right => {
                let collision_rb = map.check_collision_rb(
                    self.minion.xy.0 as i32 + self.minion.move_speed,
                    self.minion.xy.1 as i32 - 2,
                    self.minion.hit_box_xy.0,
                    self.minion.hit_box_xy.1,
                    true,
                );
                let collision_rt = map.check_collision_rt(
                    self.minion.xy.0 as i32 + self.minion.move_speed,
                    self.minion.xy.1 as i32 + 2,
                    self.minion.hit_box_xy.0,
                    true,
                );
                if collision_rb || collision_rt {
                    self.minion.move_direction = Direction::Left;
                } else {
                    let collision_lb = map.check_collision_lb(
                        self.minion.xy.0 as i32 - self.minion.hit_box_xy.0 / 2,
                        self.minion.xy.1 as i32,
                        self.minion.hit_box_xy.1 + 2,
                        false,
                    );
                    let collision_rb = map.check_collision_rb(
                        self.minion.xy.0 as i32 - self.minion.hit_box_xy.0 / 2,
                        self.minion.xy.1 as i32,
                        self.minion.hit_box_xy.0,
                        self.minion.hit_box_xy.1 + 2,
                        false,
                    );
                    if self.minion.minion_state == 1
                        && self.minion.block_id != 4
                        && collision_lb
                        && !collision_rb
                    {
                        self.minion.move_direction = Direction::Left;
                        self.minion.xy.0 -= self.minion.move_speed as f32;
                    } else {
                        self.minion.xy.0 += self.minion.move_speed as f32;
                    }
                }
            }
            _ => panic!("Koppa has wrong direction, neither Left nor Right"),
        }

        if self.minion.xy.0 < -self.minion.hit_box_xy.0 as f32 {
            self.minion.minion_state = -1;
        }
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

impl Into<Box<dyn LikeMinion>> for Koppa {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
