use crate::{
    cfg::CFG,
    enums::Direction,
    event::Event,
    map::{Map, MapResource},
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct Spring {
    minion: Minion,

    in_animation: bool,
    extra_jump: bool,
    next_frame_id: i32,
}

impl Spring {
    pub fn from(x: i32, y: i32, map: &Map) -> Self {
        let mut minion = Minion::default();
        minion.xy = (x as f32, (y + 2) as f32);
        minion.hit_box_xy = (32, 72);
        minion.block_id = match map.level_type {
            0 | 4 => 37,
            _ => 40,
        };
        Self {
            minion,
            in_animation: false,
            extra_jump: false,
            next_frame_id: 4,
        }
    }
}

impl LikeMinion for Spring {
    fn collision_effect(&mut self) {
        self.minion.collision_effect();
    }

    fn collision_with_another_unit(&mut self) {
        self.minion.collision_with_another_unit();
    }

    fn collision_with_player(
        &mut self,
        top: bool,
        _map: &mut Map,
        player: &mut crate::player::Player,
        _time_system: &sdl2::TimerSubsystem,
        _music_manager: &mut crate::music_manager::MusicManager,
        cfg: &mut CFG,
        _map_resource: &mut MapResource,
        _event: &mut Event,
    ) {
        if self.in_animation {
            return;
        }

        if top && player.jump_state.is_down() {
            player.stop_move();
            player.reset_jump();
            player.set_next_fall_frame_id(16);
            self.in_animation = true;
            self.extra_jump = false;
            cfg.key_space = false;
            return;
        }

        if player.move_direction.is_left() {
            player.set_x(player.x - player.move_speed as f32);
        } else {
            player.set_x(player.x + player.move_speed as f32);
        }
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut Map,
        _music_manager: &mut crate::music_manager::MusicManager,
    ) {
        let x_offset = (self.minion.xy.0 + map.x) as i32;
        let y_offset = self.minion.xy.1 as i32;
        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();
        cimg.draw_with_offset_rotate(canvas, x_offset, y_offset, false);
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

    fn minion_physics(&mut self, _map: &mut Map, _player: &mut crate::player::Player) {}

    fn points(&mut self, points: i32, map: &mut Map, player: &mut crate::player::Player) {
        self.minion.points(points, map, player);
    }

    fn set_minion_state(
        &mut self,
        _minion_state: i32,
        _time_system: &sdl2::TimerSubsystem,
        _player: &mut crate::player::Player,
        _map: &mut Map,
        _music_manager: &mut MusicManager,
    ) {
    }

    fn update(
        &mut self,
        map: &mut Map,
        music_manager: &mut crate::music_manager::MusicManager,
        time_system: &sdl2::TimerSubsystem,
        player: &mut crate::player::Player,
        cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        if self.in_animation {
            return;
        }

        if cfg.key_space {
            self.extra_jump = true;
            player.reset_jump();
            player.set_next_fall_frame_id(16);
        } else {
            player.stop_move();
        }

        player.set_mario_sprite_id(5);

        if self.next_frame_id > 0 {
            self.next_frame_id -= 1;
            return;
        }

        match self.minion.minion_state {
            0 => {
                self.minion.block_id = if self.minion.block_id == 37 { 38 } else { 41 };
                self.minion.minion_state = 1;
                player.set_y(player.y + 16f32);
            }
            1 => {
                self.minion.block_id = if self.minion.block_id == 38 { 39 } else { 42 };
                self.minion.minion_state = 2;
                player.set_y(player.y + 16f32);
            }
            2 => {
                self.minion.block_id = if self.minion.block_id == 39 { 38 } else { 41 };
                self.minion.minion_state = 3;
                player.set_y(player.y - 16f32);
            }
            3 => {
                self.minion.block_id = if self.minion.block_id == 38 { 37 } else { 40 };
                self.minion.minion_state = 0;
                player.set_y(player.y - 16f32);
                player.reset_jump();
                let height = if self.extra_jump { 5 } else { 0 };
                player.start_jump(height + 4, map, music_manager, time_system);
                player.set_spring_jump(true);
                player.start_move(time_system, map);
                if self.extra_jump {
                    player.set_current_jump_speed(10.5f32);
                }
                self.in_animation = false;
            }
            _ => {}
        };
        self.next_frame_id = 4;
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

impl Into<Box<dyn LikeMinion>> for Spring {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
