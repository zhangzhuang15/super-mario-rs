use crate::{
    cfg::CFG,
    enums::Direction,
    event::Event,
    map::MapResource,
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct Toad {
    minion: Minion,
}

impl Toad {
    pub fn from(x: i32, y: i32, peach: bool) -> Self {
        let mut minion = Minion::default();
        minion.xy = (x as f32, y as f32);
        minion.move_speed = 0;
        minion.collision_only_with_player = true;
        minion.minion_spawned = true;
        minion.block_id = if peach { 27 } else { 26 };
        minion.hit_box_xy = (32, 48);

        Self { minion }
    }
}

impl LikeMinion for Toad {
    fn collision_effect(&mut self) {
        self.minion.collision_effect();
    }

    fn collision_with_another_unit(&mut self) {
        self.minion.collision_with_another_unit();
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
        let x_offset = (self.minion.xy.0 + map.x) as i32;
        let y_offset = self.minion.xy.1 as i32;
        let rotate = match self.minion.move_direction {
            Direction::Left => false,
            Direction::Right => true,
            _ => panic!("toad has wrong direction, neither left nor right"),
        };
        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();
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
        _minion_state: i32,
        _time_system: &sdl2::TimerSubsystem,
        _player: &mut crate::player::Player,
        _map: &mut crate::map::Map,
        _music_manager: &mut MusicManager,
    ) {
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

impl Into<Box<dyn LikeMinion>> for Toad {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
