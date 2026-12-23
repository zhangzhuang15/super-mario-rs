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

/// 三角怪
pub struct Goombas {
    minion: Minion,
}

impl Goombas {
    pub fn from(xy: (i32, i32), block_id: i32, move_direction: Direction) -> Self {
        let mut minion = Minion::default();
        minion.xy = (xy.0 as f32, xy.1 as f32);
        minion.block_id = block_id;
        minion.move_direction = move_direction;
        minion.move_speed = 1;

        Goombas { minion }
    }
}

impl LikeMinion for Goombas {
    fn collision_effect(&mut self) {
        self.minion.collision_effect()
    }

    fn collision_with_another_unit(&mut self) {
        self.minion.collision_with_another_unit()
    }

    fn collision_with_player(
        &mut self,
        top: bool,
        map: &mut crate::map::Map,
        player: &mut crate::player::Player,
        time_system: &TimerSubsystem,
        music_manager: &mut MusicManager,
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
                self.minion.block_id = match map.level_type {
                    0 | 4 => 1,
                    1 => 9,
                    _ => 11,
                };
                self.minion.dead_time = time_system.ticks() as i32;
                player.reset_jump();
                player.start_jump(1, map, music_manager, time_system);
                self.points(100, map, player);
                music_manager.play_chunk(ChunkState::STOMP);
            }
            return;
        }

        map.player_death(true, false, player, music_manager, event);
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut crate::map::Map,
        _music_manager: &mut MusicManager,
    ) {
        let x_offset = (self.minion.xy.0 + map.x) as i32;
        let y_offset = (self.minion.xy.1 + 2f32) as i32;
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

    fn lock_minion(&mut self, time_system: &TimerSubsystem) {
        self.minion.lock_minion(time_system)
    }

    fn minion_death_animation(&mut self) {
        self.minion.minion_death_animation()
    }

    fn minion_physics(&mut self, map: &mut crate::map::Map, player: &mut Player) {
        self.minion.minion_physics(map, player)
    }

    fn points(
        &mut self,
        points: i32,
        map: &mut crate::map::Map,
        player: &mut crate::player::Player,
    ) {
        self.minion.points(points, map, player)
    }

    fn set_minion_state(
        &mut self,
        minion_state: i32,
        time_system: &TimerSubsystem,
        player: &mut Player,
        map: &mut Map,
        music_manager: &mut MusicManager,
    ) {
        self.minion.minion_state = minion_state;

        if minion_state == 1 {
            self.minion.dead_time = time_system.ticks() as i32;
        }

        self.minion
            .set_minion_state(minion_state, time_system, player, map, music_manager);
    }

    fn update(
        &mut self,
        map: &mut crate::map::Map,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
        _player: &mut Player,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        match self.minion.minion_state {
            0 => {
                self.update_x(map, music_manager);
                return;
            }
            -2 => {
                self.minion.minion_death_animation();
                return;
            }
            _ => {}
        };

        let now = time_system.ticks();
        if now - 500 >= self.minion.dead_time as u32 {
            self.minion.minion_state = -1;
        }
    }

    fn update_minion(&mut self, map: &mut crate::map::Map, player: &mut Player) -> bool {
        self.minion.update_minion(map, player)
    }

    fn update_x(
        &mut self,
        map: &mut crate::map::Map,
        music_manager: &mut crate::music_manager::MusicManager,
    ) {
        self.minion.update_x(map, music_manager)
    }

    fn update_y(&mut self, val: i32, map: &mut crate::map::Map) {
        self.minion.update_y(val, map)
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

impl Into<Box<dyn LikeMinion>> for Goombas {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
