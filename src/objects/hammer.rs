use crate::{
    cfg::{CFG, GAME_HEIGHT},
    enums::Direction,
    event::Event,
    map::{Map, MapResource},
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct Hammer {
    minion: Minion,
}

impl Hammer {
    pub fn from(x: i32, y: i32, move_direction: Direction, map: &Map) -> Self {
        let mut minion = Minion::default();
        minion.xy = (x as f32, y as f32);
        minion.move_direction = move_direction;
        minion.hit_box_xy = (24, 24);
        minion.jump_state = 1;
        minion.jump_distance = 48f32;
        minion.move_speed = 0;
        minion.collision_only_with_player = true;
        minion.minion_spawned = true;
        minion.block_id = match map.level_type {
            0 | 4 => 47,
            _ => 48,
        };

        Self { minion }
    }
}

impl LikeMinion for Hammer {
    fn collision_effect(&mut self) {
        self.minion.collision_effect();
    }

    fn collision_with_another_unit(&mut self) {
        self.minion.collision_with_another_unit();
    }

    fn collision_with_player(
        &mut self,
        _top: bool,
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
        let x_offset = (self.minion.xy.0 + map.x - 4f32) as i32;
        let y_offset = (self.minion.xy.1 - 4f32) as i32;
        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();
        if self.minion.minion_state != -2 {
            cimg.draw_with_offset_rotate(canvas, x_offset, y_offset, false);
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
            self.minion.physics_state1(map);
            return;
        }

        self.minion.current_falling_speed *= 1.06f32;

        if self.minion.current_falling_speed > self.minion.start_jump_speed {
            self.minion.current_falling_speed = self.minion.start_jump_speed;
        }

        self.minion.xy.1 += self.minion.current_falling_speed;

        if self.minion.xy.1 > GAME_HEIGHT as f32 {
            self.minion.minion_state = -1;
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
        _map: &mut Map,
        _music_manager: &mut crate::music_manager::MusicManager,
        _time_system: &sdl2::TimerSubsystem,
        _player: &mut crate::player::Player,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        if self.minion.minion_state != -2 {
            self.minion.move_speed += 1;
            match self.minion.move_speed {
                s if s > 35 => {
                    self.minion.xy.0 += match self.minion.move_direction {
                        Direction::Left => 3f32,
                        Direction::Right => -3f32,
                        _ => panic!("hammer has wrong direction, neither left nor right"),
                    };
                }
                16..35 => {
                    self.minion.xy.0 += match self.minion.move_direction {
                        Direction::Left => 2.5f32,
                        Direction::Right => -2.5f32,
                        _ => panic!("hammer has wrong direction, neither left nor right"),
                    };
                }
                _ => {
                    self.minion.xy.0 += match self.minion.move_direction {
                        Direction::Left => 2f32,
                        Direction::Right => -2f32,
                        _ => panic!("hammer has wrong direction, neither left nor right"),
                    };
                }
            };
            return;
        }

        self.minion.minion_death_animation();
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

impl Into<Box<dyn LikeMinion>> for Hammer {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
