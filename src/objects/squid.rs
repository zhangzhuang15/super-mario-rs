use sdl2::libc::{rand, srand, time};

use crate::{
    cfg::{CFG, GAME_HEIGHT},
    enums::Direction,
    event::Event,
    map::MapResource,
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct Squid {
    pub move_distance_xy: (i32, i32),
    minion: Minion,
}

impl Squid {
    pub fn from(x: i32, y: i32) -> Self {
        let mut minion = Minion::default();
        minion.xy = (x as f32, y as f32);
        minion.hit_box_xy.0 = 32;
        minion.block_id = 29;
        minion.move_direction = Direction::Right;
        minion.move_speed = 2;
        minion.collision_only_with_player = true;

        unsafe {
            srand(time(std::ptr::null_mut()) as u32);
        };

        Self {
            move_distance_xy: (96, 32),
            minion,
        }
    }

    pub fn change_block_id(&mut self) {
        self.minion.block_id = match self.minion.block_id {
            28 => 29,
            _ => 28,
        };

        self.minion.hit_box_xy.1 = 28;
    }
}

impl LikeMinion for Squid {
    fn collision_effect(&mut self) {
        self.minion.collision_effect();
    }

    fn collision_with_another_unit(&mut self) {
        self.minion.collision_with_another_unit();
    }

    fn collision_with_player(
        &mut self,
        _top: bool,
        map: &mut crate::map::Map,
        player: &mut crate::player::Player,
        _time_system: &sdl2::TimerSubsystem,
        music_manager: &mut crate::music_manager::MusicManager,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        map.player_death(true, false, player, music_manager, event);
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut crate::map::Map,
        _music_manager: &mut crate::music_manager::MusicManager,
    ) {
        let x_offset = (self.minion.xy.0 + map.x) as i32;
        let y_offset = self.minion.xy.1 as i32;
        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();
        cimg.draw_with_offset(canvas, x_offset, y_offset);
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
        map: &mut crate::map::Map,
        _music_manager: &mut crate::music_manager::MusicManager,
        _time_system: &sdl2::TimerSubsystem,
        player: &mut crate::player::Player,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        if !map.underwater {
            return;
        }

        match self.move_distance_xy {
            (x, y) if x <= 0 && y > 0 => {
                self.minion.xy.1 += 1f32;
                self.move_distance_xy.1 -= 1;
                if self.move_distance_xy.1 == 0 {
                    self.change_block_id();
                }
            }
            (x, y) if x <= 0 && y <= 0 => {
                if self.minion.xy.1 + 52f32 > player.y {
                    self.minion.move_direction =
                        if player.x - map.x + (player.hit_box_x() / 2) as f32 > self.minion.xy.0 {
                            Direction::Left
                        } else {
                            Direction::Right
                        };
                    let rand_value = unsafe { rand() };
                    self.move_distance_xy.0 = 96 + rand_value % 32;
                    self.change_block_id();
                } else {
                    self.minion.xy.1 += 1f32;
                }
            }
            (x, _) if x > 0 => {
                if self.move_distance_xy.0 == 64 {
                    self.change_block_id();
                }

                self.minion.xy.0 += match self.minion.move_direction {
                    Direction::Left => 2f32,
                    Direction::Right => -2f32,
                    _ => panic!("squid has wrong direction, neither left nor right"),
                };

                if self.minion.xy.1 > (GAME_HEIGHT - 12 * 32 - 4) as f32 {
                    self.minion.xy.1 -= 2f32;
                }

                self.move_distance_xy.0 -= 2;
                if self.move_distance_xy.0 <= 0 {
                    self.change_block_id();
                    self.move_distance_xy.1 = 32;
                }
            }
            _ => {}
        }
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

impl Into<Box<dyn LikeMinion>> for Squid {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
