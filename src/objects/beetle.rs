use sdl2::TimerSubsystem;

use crate::{
    cfg::CFG,
    enums::{ChunkState, Direction},
    event::Event,
    map::{Map, MapResource},
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
    player::Player,
};

pub struct Beetle {
    minion: Minion,
}

impl Beetle {
    pub fn from(x: i32, y: i32, move_direction: Direction, map: &Map) -> Self {
        let mut minion = Minion::default();
        minion.xy = (x as f32, y as f32);
        minion.move_direction = move_direction;
        minion.block_id = match map.level_type {
            0 | 4 => 53,
            1 => 55,
            _ => 57,
        };

        Self { minion }
    }
}

impl LikeMinion for Beetle {
    fn collision_effect(&mut self) {
        if self.minion.minion_state == 0 {
            self.minion.move_direction = match self.minion.move_direction {
                Direction::Left => Direction::Right,
                Direction::Right => Direction::Left,
                _ => panic!("Beetle has wrong direction, neither left nor right"),
            };
        }
    }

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
        if player.star_effect {
            self.set_minion_state(-2, time_system, player, map, music_manager);
            return;
        }

        if top {
            if self.minion.minion_state == 0 {
                self.minion.minion_state = 1;
                self.minion.block_id += 1;
                player.reset_jump();
                player.start_jump(1, map, music_manager, time_system);
                player.set_y(player.y - 4f32);
                self.points(100, map, player);
                music_manager.play_chunk(ChunkState::STOMP);
                self.minion.move_speed = 0;
                self.minion.kill_other_units = true;
            } else {
                if self.minion.move_speed > 0 {
                    self.minion.move_speed = 0;
                } else {
                    let left_edge = (self.minion.xy.0 + self.minion.hit_box_xy.0 as f32) / 2f32;
                    let left_edge_max_value = player.x - map.x + (player.hit_box_x() / 2) as f32;
                    self.minion.move_direction = match left_edge < left_edge_max_value {
                        true => Direction::Left,
                        false => Direction::Right,
                    };
                    self.minion.move_speed = 6;
                }

                player.set_y(player.y - 4f32);
                player.reset_jump();
                player.start_jump(1, map, music_manager, time_system);
                self.points(100, map, player);
                music_manager.play_chunk(ChunkState::STOMP);
            }
            return;
        }

        if self.minion.minion_state == 1 {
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

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut Map,
        _music_manager: &mut crate::music_manager::MusicManager,
    ) {
        let map_x = map.x;
        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();
        let x_offset = (self.minion.xy.0 + map_x) as i32;
        let y_offset = self.minion.xy.1 as i32;
        if self.minion.minion_state != -2 {
            let rotate = match self.minion.move_direction {
                Direction::Left => false,
                Direction::Right => true,
                _ => panic!("beetle has wrong direction, neither left or right"),
            };
            cimg.draw_with_offset_rotate(canvas, x_offset, y_offset, rotate);
        } else {
            cimg.draw_vert(canvas, x_offset, y_offset);
        }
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

    fn minion_physics(&mut self, map: &mut Map, player: &mut Player) {
        self.minion.minion_physics(map, player);
    }

    fn points(&mut self, points: i32, map: &mut Map, player: &mut Player) {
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
        if self.minion.minion_state != -2 || player.star_effect {
            self.minion
                .set_minion_state(minion_state, time_system, player, map, music_manager);
        } else {
            self.minion.move_direction = match self.minion.move_direction {
                Direction::Left => Direction::Right,
                Direction::Right => Direction::Left,
                _ => panic!("Beetle has wrong direction, neither left or right"),
            };
        }
    }

    fn update(
        &mut self,
        map: &mut Map,
        music_manager: &mut crate::music_manager::MusicManager,
        _time_system: &sdl2::TimerSubsystem,
        _player: &mut Player,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        if self.minion.minion_state == -2 {
            self.minion.minion_death_animation();
        } else {
            self.minion.update_x(map, music_manager);
        }
    }

    fn update_minion(&mut self, map: &mut Map, player: &mut Player) -> bool {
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

impl Into<Box<dyn LikeMinion>> for Beetle {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
