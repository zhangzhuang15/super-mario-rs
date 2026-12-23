use sdl2::{TimerSubsystem, render::Canvas, video::Window};

use crate::{
    cfg::{CFG, GAME_HEIGHT},
    enums::{AnimationType, Direction, EventType},
    event::Event,
    map::{Map, MapResource},
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
    player::Player,
};

pub struct Vine {
    xy: (i32, i32),
    minion: Minion,
}

impl Vine {
    pub fn from(xy: (i32, i32), minion_state: i32, block_id: i32) -> Self {
        let mut minion = Minion::default();
        minion.xy = (
            (xy.0 * 32 + 4) as f32,
            (GAME_HEIGHT as i32 - 16 - xy.1 * 32) as f32,
        );
        minion.minion_state = minion_state;
        minion.block_id = block_id;
        minion.move_speed = 0;
        minion.collision_only_with_player = true;
        minion.minion_spawned = true;
        minion.hit_box_xy = (24, -32);

        Self { xy, minion }
    }
}

impl LikeMinion for Vine {
    fn collision_effect(&mut self) {
        self.minion.collision_effect()
    }

    fn collision_with_another_unit(&mut self) {
        self.minion.collision_with_another_unit()
    }

    fn collision_with_player(
        &mut self,
        _top: bool,
        map: &mut Map,
        player: &mut crate::player::Player,
        _time_system: &TimerSubsystem,
        _music_manager: &mut MusicManager,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        if self.minion.minion_state != 0 {
            return;
        }

        map.set_in_event(true);

        player.reset_jump();
        player.stop_move();

        event.reset_data();
        event.set_event_type_id(EventType::Normal);
        event.set_speed(2);
        event.set_new_level_type(map.level_type);
        event.set_new_current_level(map.current_level_id);
        event.set_new_move_map(true);
        event.set_delay(0);
        event.set_in_event(false);
        event.set_new_underwater(false);

        if self.minion.xy.0 + (self.minion.hit_box_xy.0 / 2) as f32 > player.x - map.x {
            event.old_dir.push(AnimationType::RIGHT);
            event.old_length.push(player.hit_box_x() - 4);
        } else {
            event.old_dir.push(AnimationType::LEFT);
            event.old_length.push(player.hit_box_x() - 4);
        }

        let final_value = player.hit_box_y() + player.y as i32;
        for _ in (0..final_value).step_by(32) {
            event.old_dir.push(AnimationType::VINE1);
            event.old_length.push(16);
            event.old_dir.push(AnimationType::VINE2);
            event.old_length.push(16);
        }

        match map.current_level_id {
            4 | 8 => {
                event.set_new_map_x(-270 * 32);
                event.set_new_player_xy((128, GAME_HEIGHT as i32 - player.hit_box_y()));
                event.old_dir.push(AnimationType::VINESPAWN);
                event.old_length.push(274);
            }

            13 => {
                event.set_new_map_x(-310 * 32);
                event.set_new_level_type(0);
                event.set_new_player_xy((128, GAME_HEIGHT as i32 - player.hit_box_y()));
                event.old_dir.push(AnimationType::VINESPAWN);
                event.old_length.push(314);
            }
            17 => {
                event.set_new_map_x(-325 * 32);
                event.set_new_level_type(0);
                event.set_new_player_xy((128, GAME_HEIGHT as i32 - player.hit_box_y()));
                event.old_dir.push(AnimationType::VINESPAWN);
                event.old_length.push(329);
            }
            21 => {
                event.set_new_map_x(-390 * 32);
                event.set_new_level_type(4);
                event.set_new_player_xy((128, GAME_HEIGHT as i32 - player.hit_box_y()));
                event.old_dir.push(AnimationType::VINESPAWN);
                event.old_length.push(394);
            }
            _ => {}
        }

        event.old_dir.push(AnimationType::NOTHING);
        event.old_length.push(60);

        for _ in 0..2 {
            event.new_dir.push(AnimationType::VINE1);
            event.new_length.push(16);
            event.new_dir.push(AnimationType::VINE2);
            event.new_length.push(16);
        }
    }

    fn draw(
        &mut self,
        canvas: &mut Canvas<Window>,
        map: &mut Map,
        _music_manager: &mut MusicManager,
    ) {
        let map_x = map.x as i32;
        let minion_block = map.get_minion_block_mut(self.minion.block_id - 1);
        minion_block.draw(
            canvas,
            self.xy.0 * 32 + map_x,
            GAME_HEIGHT as i32 - 16 - self.xy.1 * 32 - self.minion.jump_distance as i32,
        );

        if self.minion.jump_distance >= 32f32 {
            let map_x = map.x;
            let cimg = map
                .get_minion_block_mut(self.minion.block_id)
                .borrow_sprite_mut()
                .get_current_texture();
            let val = (self.minion.jump_distance as i32) / 32 - 1;
            let x_offset = self.xy.0 * 32 + map_x as i32;
            for i in 0..val {
                let y_offset = GAME_HEIGHT as i32 + 16 - self.xy.1 * 32 + i * 32
                    - self.minion.jump_distance as i32;
                cimg.draw_with_offset_rotate(canvas, x_offset, y_offset, false);
            }
        }

        let map_block = map.get_map_block(self.xy.0, self.xy.1);
        let block_id = map_block.block_id;
        let x_offset = self.xy.0 * 32 + map.x as i32;
        let y_offset = GAME_HEIGHT as i32 - 16 - self.xy.1 * 32 - map_block.y;
        map.get_block_mut(block_id).draw(canvas, x_offset, y_offset);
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

    fn minion_physics(&mut self, _map: &mut crate::map::Map, _player: &mut Player) {}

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
        self.minion
            .set_minion_state(minion_state, time_system, player, map, music_manager)
    }

    fn update(
        &mut self,
        _map: &mut Map,
        _music_manager: &mut MusicManager,
        _time_system: &TimerSubsystem,
        _player: &mut Player,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        if self.minion.minion_state == 0 {
            if GAME_HEIGHT as f32 + 16f32 - (self.xy.1 * 32) as f32 >= self.minion.jump_distance {
                self.minion.jump_distance += 2f32;
                self.minion.hit_box_xy.1 += 2;
                self.minion.xy.1 -= 2f32;
            }
            return;
        }

        if self.minion.jump_distance < 256f32 {
            self.minion.jump_distance += 2f32;
            self.minion.hit_box_xy.1 += 2;
            self.minion.xy.1 -= 2f32;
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

// 按照 Rust doc 的说法，优先实现 From trait,
// 而不是 Into trait。没感觉到有什么特别的。
impl From<Vine> for Box<dyn LikeMinion> {
    fn from(value: Vine) -> Self {
        Box::new(value)
    }
}
