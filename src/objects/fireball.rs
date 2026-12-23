use std::f64::consts::PI;

use crate::{
    cfg::CFG,
    enums::Direction,
    event::Event,
    map::MapResource,
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct Fireball {
    minion: Minion,

    radius: i32,
    angle: f64,
    center_xy: (i32, i32),
    slice: f64,
    slice_id: i32,
}

impl Fireball {
    pub fn from(x: i32, y: i32, radius: i32, slice_id: i32, move_direction: Direction) -> Self {
        let mut minion = Minion::default();
        minion.hit_box_xy = (16, 16);
        minion.move_direction = move_direction;
        minion.collision_only_with_player = true;
        minion.minion_spawned = true;
        minion.block_id = 23;

        let slice = 2f64 * PI / 360f64;
        let angle = slice_id as f64 * slice;
        minion.xy = (
            x as f32 + (radius as f64 * angle.cos()) as f32,
            y as f32 + (radius as f64 * angle.sin()) as f32,
        );

        Self {
            minion,
            radius,
            angle,
            center_xy: (x, y),
            slice,
            slice_id,
        }
    }
}

impl LikeMinion for Fireball {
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
        let map_x = map.x;
        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();

        cimg.draw_with_offset(
            canvas,
            (self.minion.xy.0 + map_x) as i32,
            self.minion.xy.1 as i32,
        );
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
        self.angle = self.slice * self.slice_id as f64;
        let (center_x, center_y) = self.center_xy;
        let angle = self.angle;
        let radius = self.radius;
        self.minion.xy = (
            center_x as f32 + (radius as f64 * angle.cos()) as f32,
            center_y as f32 + (radius as f64 * angle.sin()) as f32,
        );
        match self.minion.move_direction {
            Direction::Left => {
                self.slice_id = if self.slice_id <= 0 {
                    360
                } else {
                    self.slice_id - 2
                };
            }
            Direction::Right => {
                self.slice_id = if self.slice_id > 359 {
                    0
                } else {
                    self.slice_id + 2
                };
            }
            _ => panic!("fireball has wrong direction, neither left nor right"),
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
        _map: &mut crate::map::Map,
        _music_manager: &mut crate::music_manager::MusicManager,
    ) {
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

impl Into<Box<dyn LikeMinion>> for Fireball {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
