use crate::{
    enums::Direction,
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct Flower {
    minion: Minion,

    in_spawn_state: bool,
    in_spawn_y: i32,
    xy: (i32, i32),
}

impl Flower {
    pub fn from(xy_pos: (i32, i32), xy: (i32, i32)) -> Self {
        let mut minion = Minion::default();
        minion.xy = (xy_pos.0 as f32, xy_pos.1 as f32);
        minion.block_id = 6;
        minion.move_speed = 2;
        minion.minion_spawned = true;
        minion.move_direction = Direction::Right;
        minion.collision_only_with_player = true;

        Self {
            minion,
            in_spawn_state: true,
            in_spawn_y: 32,
            xy,
        }
    }
}

impl LikeMinion for Flower {
    fn get_minion_state(&self) -> i32 {
        self.minion.minion_state
    }

    fn get_move_direction(&self) -> Direction {
        self.minion.move_direction
    }

    fn set_move_direction(&mut self, move_direction: Direction) {
        self.minion.move_direction = move_direction;
    }

    fn collise_only_with_player(&self) -> bool {
        self.minion.collision_only_with_player
    }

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
        _cfg: &mut crate::cfg::CFG,
        _map_resource: &mut crate::map::MapResource,
        _event: &mut crate::event::Event,
    ) {
        if !self.in_spawn_state && self.minion.minion_state >= 0 {
            player.set_power_lvl(player.power_lvl + 1, music_manager, map);
            self.minion.minion_state = -1;
        }
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut crate::map::Map,
        _music_manager: &mut crate::music_manager::MusicManager,
    ) {
        if self.minion.minion_state < 0 {
            return;
        }

        let x_offset = self.minion.xy.0 as i32 + map.x as i32;
        let y_offset = self.minion.xy.1 as i32 + 2;
        map.get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture()
            .draw_with_offset_rotate(canvas, x_offset, y_offset, false);

        if self.in_spawn_state {
            let block_id = match map.level_type {
                0 | 4 => 9,
                _ => 56,
            };
            let mut y_offset = -map.get_map_block(self.xy.0, self.xy.1).y + 2;
            y_offset += self.minion.xy.1 as i32 + 32 - self.in_spawn_y;
            map.get_block_mut(block_id)
                .borrow_sprite_mut()
                .get_current_texture()
                .draw_with_offset_rotate(canvas, x_offset, y_offset, false);
        }
    }

    fn get_block_id(&self) -> i32 {
        self.minion.block_id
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

    fn get_power_up(&self) -> bool {
        self.minion.get_power_up()
    }

    fn get_xy(&self) -> (f32, f32) {
        self.minion.xy
    }

    fn lock_minion(&mut self, time_system: &sdl2::TimerSubsystem) {
        self.minion.lock_minion(time_system);
    }

    fn minion_death_animation(&mut self) {
        self.minion.minion_death_animation();
    }

    fn minion_physics(&mut self, map: &mut crate::map::Map, player: &mut crate::player::Player) {
        self.minion.minion_physics(map, player);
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

    fn set_on_another_minion(&mut self, val: bool) {
        self.minion.on_another_minion = val;
    }

    fn update(
        &mut self,
        _map: &mut crate::map::Map,
        _music_manager: &mut crate::music_manager::MusicManager,
        _time_system: &sdl2::TimerSubsystem,
        _player: &mut crate::player::Player,
        _cfg: &mut crate::cfg::CFG,
        _map_resource: &mut crate::map::MapResource,
    ) {
        if !self.in_spawn_state {
            return;
        }

        if self.in_spawn_y <= 0 {
            self.in_spawn_state = false;
            return;
        }

        if self.minion.xy.1 > -5f32 {
            self.in_spawn_y -= 2;
            self.minion.xy.1 -= 2f32;
        } else {
            self.in_spawn_y -= 1;
            self.minion.xy.1 -= 1f32;
        }
    }

    fn update_minion(
        &mut self,
        _map: &mut crate::map::Map,
        _player: &mut crate::player::Player,
    ) -> bool {
        self.minion.minion_spawned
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
}

impl Into<Box<dyn LikeMinion>> for Flower {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
