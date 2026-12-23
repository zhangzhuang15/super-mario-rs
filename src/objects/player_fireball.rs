use crate::{
    cfg::{CFG, GAME_HEIGHT},
    enums::{ChunkState, Direction},
    event::Event,
    map::MapResource,
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct PlayerFireball {
    minion: Minion,

    destroy: bool,
    destroy_frame_id: i32,
}

impl PlayerFireball {
    pub fn from(x: i32, y: i32, move_direction: Direction) -> Self {
        let mut minion = Minion::default();
        minion.xy = (x as f32, y as f32);
        minion.hit_box_xy = (16, 16);
        minion.move_direction = move_direction;
        minion.kill_other_units = true;
        minion.minion_spawned = true;
        minion.move_speed = 14;
        minion.block_id = 62;
        minion.jump_state = 2;

        Self {
            minion,
            destroy: false,
            destroy_frame_id: 15,
        }
    }
}

impl LikeMinion for PlayerFireball {
    fn collision_effect(&mut self) {}

    fn collision_with_another_unit(&mut self) {
        self.destroy = true;
        self.minion.collision_only_with_player = true;
    }

    fn collision_with_player(
        &mut self,
        _top: bool,
        _map: &mut crate::map::Map,
        _player: &mut crate::player::Player,
        _time_system: &sdl2::TimerSubsystem,
        _music_manager: &mut crate::music_manager::MusicManager,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
        _event: &mut Event,
    ) {
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut crate::map::Map,
        _music_manager: &mut crate::music_manager::MusicManager,
    ) {
        let rotate = match self.minion.move_direction {
            Direction::Left => false,
            Direction::Right => true,
            _ => panic!("player fireball has wrong direction, neither left nor right"),
        };
        let x_offset = (self.minion.xy.0 + map.x) as i32;
        let y_offset = self.minion.xy.1 as i32;

        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();

        if !self.destroy {
            cimg.draw_with_offset_rotate(canvas, x_offset, y_offset, rotate);
            return;
        }

        let x_offset = x_offset
            + match self.minion.move_direction {
                Direction::Left => 16,
                _ => 0,
            };
        let y_offset = self.minion.xy.1 as i32 - 8;
        cimg.draw_with_offset_rotate(canvas, x_offset, y_offset, rotate);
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

    fn minion_physics(&mut self, map: &mut crate::map::Map, player: &mut crate::player::Player) {
        if !self.destroy {
            self.minion.minion_physics(map, player);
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
        _minion_state: i32,
        _time_system: &sdl2::TimerSubsystem,
        _player: &mut crate::player::Player,
        _map: &mut crate::map::Map,
        _music_manager: &mut MusicManager,
    ) {
    }

    fn update(
        &mut self,
        map: &mut crate::map::Map,
        music_manager: &mut crate::music_manager::MusicManager,
        _time_system: &sdl2::TimerSubsystem,
        _player: &mut crate::player::Player,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        if self.destroy {
            self.minion.block_id = match self.destroy_frame_id {
                6..11 => 64,
                1..6 => 65,
                val if val > 10 => 63,
                _ => {
                    self.minion.minion_state = -1;
                    self.minion.block_id
                }
            };
            self.destroy_frame_id -= 1;
            return;
        }

        match self.minion.jump_state {
            0 => {
                self.minion.jump_state = 1;
                self.minion.current_jump_speed = self.minion.start_jump_speed;
                self.minion.jump_distance = 34f32;
                self.minion.current_jump_distance = 0f32;
            }
            1 => {
                self.update_y(-1, map);
                self.minion.current_jump_distance += 1f32;

                if self.minion.jump_distance < self.minion.current_jump_distance {
                    self.minion.jump_state = 2;
                }
            }
            _ => {
                let x = self.minion.xy.0 as i32 + 2;
                let y = self.minion.xy.1 as i32 + 2;
                let collision_lb = map.check_collision_lb(x, y, self.minion.hit_box_xy.1, true);

                let x = self.minion.xy.0 as i32 - 2;
                let collision_rb = map.check_collision_rb(
                    x,
                    y,
                    self.minion.hit_box_xy.0,
                    self.minion.hit_box_xy.1,
                    true,
                );

                if !collision_lb && !collision_rb && !self.minion.on_another_minion {
                    self.update_y(1, map);
                    self.minion.jump_state = 2;

                    if self.minion.xy.1 >= GAME_HEIGHT as f32 {
                        self.minion.minion_state = -1;
                    }
                } else {
                    self.minion.jump_state = 0;
                    self.minion.on_another_minion = false;
                }
            }
        };

        self.update_x(map, music_manager);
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
        match self.minion.move_direction {
            Direction::Left => {
                let x = self.minion.xy.0 as i32 - self.minion.move_speed;
                let y = self.minion.xy.1 as i32 - 2;
                let collision_lb = map.check_collision_lb(x, y, self.minion.hit_box_xy.1, true);

                let y = self.minion.xy.1 as i32 + 2;
                let collision_lt = map.check_collision_lt(x, y, true);

                if collision_lb || collision_lt {
                    self.destroy = true;
                    self.minion.collision_only_with_player = true;
                    music_manager.play_chunk(ChunkState::BLOCKHIT);
                } else {
                    self.minion.xy.0 -= if self.minion.jump_state == 0 {
                        self.minion.move_speed as f32
                    } else {
                        self.minion.move_speed as f32 / 2f32
                    };
                }
            }
            Direction::Right => {
                let x = self.minion.xy.0 as i32 + self.minion.move_speed;
                let y = self.minion.xy.1 as i32 - 2;
                let collision_rb = map.check_collision_rb(
                    x,
                    y,
                    self.minion.hit_box_xy.0,
                    self.minion.hit_box_xy.1,
                    true,
                );

                let y = self.minion.xy.1 as i32 + 2;
                let collision_rt = map.check_collision_rt(x, y, self.minion.hit_box_xy.0, true);

                if collision_rb || collision_rt {
                    self.destroy = true;
                    self.minion.collision_only_with_player = true;
                    music_manager.play_chunk(ChunkState::BLOCKHIT);
                } else {
                    self.minion.xy.0 += if self.minion.jump_state == 0 {
                        self.minion.move_speed as f32
                    } else {
                        self.minion.move_speed as f32 / 2f32
                    };
                }
            }
            _ => {}
        };

        if self.minion.xy.0 < (-self.minion.hit_box_xy.0) as f32 {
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

impl Into<Box<dyn LikeMinion>> for PlayerFireball {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
