use crate::{
    cfg::GAME_HEIGHT,
    enums::{ChunkState, Direction},
    event::Event,
    map::{Map, MapResource},
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
    player::Player,
};

pub struct BulletBill {
    minion: Minion,
}

impl BulletBill {
    pub fn from(
        x: i32,
        y: i32,
        minion_state: i32,
        player: &mut Player,
        map: &mut Map,
        music_manager: &mut MusicManager,
    ) -> Self {
        let mut minion = Minion::default();
        minion.xy = (x as f32, (y - 2) as f32);
        minion.move_speed = 4;
        minion.hit_box_xy.1 = 30;
        minion.collision_only_with_player = true;
        minion.minion_spawned = true;
        minion.minion_state = minion_state;
        minion.current_jump_speed = map.get_block_id_x(x + 16) as f32;
        minion.current_falling_speed = map.get_block_id_y(y - 2) as f32;
        minion.block_id = if map.current_level_id == 22 { 60 } else { 59 };
        minion.current_jump_distance = if map.current_level_id == 17 {
            73f32 * 32f32
        } else {
            0f32
        };
        minion.jump_state = if map.current_level_id == 17 {
            303 * 32
        } else {
            map.map_width * 32
        };
        let val = player.x - map.x + (player.hit_box_x() / 2) as f32;
        minion.move_direction = if val < (x + minion.hit_box_xy.0) as f32 {
            Direction::Left
        } else {
            Direction::Right
        };
        music_manager.play_chunk(ChunkState::BULLETBILL);

        Self { minion }
    }
}

impl LikeMinion for BulletBill {
    fn collision_effect(&mut self) {
        self.minion.collision_effect();
    }

    fn collision_with_another_unit(&mut self) {
        self.minion.collision_with_another_unit();
    }

    fn collision_with_player(
        &mut self,
        top: bool,
        map: &mut Map,
        player: &mut Player,
        time_system: &sdl2::TimerSubsystem,
        music_manager: &mut MusicManager,
        _cfg: &mut crate::cfg::CFG,
        _map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        if player.star_effect || top {
            self.set_minion_state(-2, time_system, player, map, music_manager);
        } else {
            map.player_death(true, false, player, music_manager, event);
        }
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut Map,
        _music_manager: &mut MusicManager,
    ) {
        let x_offset = (self.minion.xy.0 + map.x) as i32;
        let y_offset = self.minion.xy.1 as i32;
        let rotate = self.minion.move_direction.is_left();
        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();
        if self.minion.minion_state == -2 {
            cimg.draw_vert(canvas, x_offset, y_offset);
        } else {
            cimg.draw_with_offset_rotate(canvas, x_offset, y_offset + 2, rotate);
        }

        if self.minion.minion_state == 0 {
            let x_offset = (self.minion.current_jump_speed * 32f32 + map.x) as i32;
            let y_offset = (GAME_HEIGHT as f32 - 16f32 - self.minion.current_falling_speed * 32f32)
                as i32
                + 32;
            map.get_block_mut(145).draw(canvas, x_offset, y_offset);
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

    fn minion_physics(&mut self, _map: &mut Map, _player: &mut Player) {}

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
        self.minion
            .set_minion_state(minion_state, time_system, player, map, music_manager);
    }

    fn update(
        &mut self,
        _map: &mut Map,
        _music_manager: &mut MusicManager,
        _time_system: &sdl2::TimerSubsystem,
        _player: &mut Player,
        _cfg: &mut crate::cfg::CFG,
        _map_resource: &mut MapResource,
    ) {
        if self.minion.minion_state == -2 {
            self.minion.minion_death_animation();
            return;
        }

        self.minion.xy.0 += if self.minion.move_direction.is_left() {
            -self.minion.move_speed as f32
        } else {
            self.minion.move_speed as f32
        };

        let (x, _) = self.minion.xy;
        let (hit_box_x, _) = self.minion.hit_box_xy;
        if x + (hit_box_x as f32) < self.minion.current_jump_distance
            || x > self.minion.jump_state as f32
        {
            self.minion.minion_state = -1;
        }
    }

    fn update_minion(&mut self, map: &mut Map, player: &mut Player) -> bool {
        self.minion.update_minion(map, player)
    }

    fn update_x(&mut self, map: &mut Map, music_manager: &mut MusicManager) {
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

impl Into<Box<dyn LikeMinion>> for BulletBill {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
