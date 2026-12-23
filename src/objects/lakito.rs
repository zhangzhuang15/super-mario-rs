use sdl2::libc::{rand, srand, time};

use crate::{
    cfg::CFG,
    enums::Direction,
    event::Event,
    map::MapResource,
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct Lakito {
    minion: Minion,

    max_x_pos: i32,
    next_spikey_frame_id: i32,
    end: bool,
    follow_player: bool,
}

impl Lakito {
    pub fn from(x: i32, y: i32, max_x_pos: i32) -> Self {
        let mut minion = Minion::default();
        minion.xy = ((x + 16) as f32, y as f32);
        minion.hit_box_xy = (32, 26);
        minion.block_id = 50;
        minion.collision_only_with_player = true;
        minion.minion_spawned = true;

        unsafe {
            srand(time(std::ptr::null_mut()) as u32);
        };

        Self {
            minion,
            end: false,
            follow_player: false,
            max_x_pos,
            next_spikey_frame_id: 128,
        }
    }
}

impl LikeMinion for Lakito {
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
        if player.star_effect || top {
            self.set_minion_state(-2, time_system, player, map, music_manager);
        } else if !self.end {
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
        let y_offset = self.minion.xy.1 as i32 - 16;
        let rotate = match self.minion.move_direction {
            Direction::Left => false,
            Direction::Right => true,
            _ => panic!("lakito has wrong direction, neither left nor right"),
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
        map_resource: &mut MapResource,
    ) {
        if self.minion.minion_state == -2 {
            self.minion.minion_death_animation();
            return;
        }

        if self.minion.xy.0 > self.max_x_pos as f32 {
            self.end = true;
        }

        if self.end {
            self.minion.xy.0 -= 1f32;

            if self.minion.xy.0 < -self.minion.hit_box_xy.0 as f32 {
                self.minion.minion_state = -1;
            }

            return;
        }

        if self.minion.xy.0 < -map.x - 64f32 {
            self.minion.xy.0 = -map.x - 32f32;
        }

        let x_offset = player.x - map.x + (player.hit_box_x() / 2 + 32 * player.move_speed) as f32;
        if self.minion.xy.0 <= x_offset && player.moving && player.move_direction.is_left() {
            self.minion.move_speed =
                player.move_speed + if self.minion.xy.0 < x_offset { 1 } else { 0 };
            self.minion.xy.0 += self.minion.move_speed as f32;
            self.follow_player = true;
            self.minion.move_direction = Direction::Left;
        } else {
            if self.follow_player {
                if self.minion.move_speed > 0 {
                    self.minion.xy.0 += self.minion.move_speed as f32;
                    self.minion.move_speed -= 1;
                } else {
                    self.follow_player = false;
                }
            } else {
                if self.minion.move_direction.is_right() {
                    self.minion.xy.0 -= 1f32;
                    if self.minion.xy.0 < player.x - map.x + (player.hit_box_x() / 2 - 128) as f32 {
                        self.minion.move_direction = Direction::Left;
                    }
                } else {
                    self.minion.xy.0 += 1f32;
                    if self.minion.xy.0 < player.x - map.x + (player.hit_box_x() / 2 + 128) as f32 {
                        self.minion.move_direction = Direction::Right;
                    }
                }
            }
        }

        let rand_value = unsafe { rand() };
        if self.next_spikey_frame_id < rand_value % 85 {
            self.minion.block_id = 49;
        }

        if self.next_spikey_frame_id <= 0 {
            let (x, y) = self.minion.xy;
            map.add_spikey(x as i32, (y as i32) - 32, map_resource);
            let rand_value = unsafe { rand() };
            self.next_spikey_frame_id = 135 + rand_value % 175;
            self.minion.block_id = 50;
        } else {
            self.next_spikey_frame_id -= 1;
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

impl Into<Box<dyn LikeMinion>> for Lakito {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
