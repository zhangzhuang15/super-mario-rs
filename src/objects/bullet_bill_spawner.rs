use sdl2::libc::{rand, srand, time};

use crate::{
    cfg::GAME_WIDTH,
    event::Event,
    map::MapResource,
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct BulletBillSpawner {
    minion: Minion,
    next_bullet_bill_frame_id: i32,
}

impl BulletBillSpawner {
    pub fn from(x: i32, y: i32, minion_state: i32) -> Self {
        unsafe {
            srand(time(std::ptr::null_mut()) as u32);
        };

        let mut minion = Minion::default();
        minion.xy = (x as f32, y as f32);
        minion.move_speed = 0;
        minion.collision_only_with_player = true;
        minion.minion_state = minion_state;
        minion.block_id = 0;
        minion.minion_spawned = minion_state != 0;

        Self {
            minion,
            next_bullet_bill_frame_id: 12,
        }
    }
}

impl LikeMinion for BulletBillSpawner {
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
        cfg: &mut crate::cfg::CFG,
        map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        self.minion.collision_with_player(
            top,
            map,
            player,
            time_system,
            music_manager,
            cfg,
            map_resource,
            event,
        );
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut crate::map::Map,
        music_manager: &mut crate::music_manager::MusicManager,
    ) {
        self.minion.draw(canvas, map, music_manager);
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
        music_manager: &mut crate::music_manager::MusicManager,
        _time_system: &sdl2::TimerSubsystem,
        player: &mut crate::player::Player,
        _cfg: &mut crate::cfg::CFG,
        map_resource: &mut MapResource,
    ) {
        if self.next_bullet_bill_frame_id > 0 {
            let x_offset = player.x - map.x + (player.hit_box_x() / 2) as f32;
            if x_offset > self.minion.xy.0 - 96f32 && x_offset < self.minion.xy.0 + 96f32 {
                self.next_bullet_bill_frame_id -= 1;
            }
            return;
        }

        if self.minion.minion_state != 0 {
            let x = GAME_WIDTH as i32 - map.x as i32 + self.minion.hit_box_xy.0 * 2;
            let rand_value = unsafe { rand() };
            let y = self.minion.xy.1 as i32 - rand_value % 9 * 32 - 16;
            map.add_bullet_bill(
                x,
                y,
                self.minion.minion_state,
                player,
                music_manager,
                map_resource,
            );

            let rand_value = unsafe { rand() };
            self.next_bullet_bill_frame_id = 80 + rand_value % 96;
            return;
        }

        let min_value = -map.x - 64f32;
        let max_value = -map.x + (GAME_WIDTH as i32 + 64 + self.minion.hit_box_xy.0) as f32;
        let (x, y) = self.minion.xy;
        if x > min_value && x < max_value {
            let x_offset = player.x - map.x + (player.hit_box_x() / 2) as f32;
            if x_offset > x - 96f32 && x_offset < x + 96f32 {
                map.add_bullet_bill(
                    x as i32,
                    (y as i32) - 14,
                    self.minion.minion_state,
                    player,
                    music_manager,
                    map_resource,
                );
            }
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

    fn get_move_direction(&self) -> crate::enums::Direction {
        self.minion.move_direction
    }

    fn set_move_direction(&mut self, move_direction: crate::enums::Direction) {
        self.minion.move_direction = move_direction;
    }
}

impl Into<Box<dyn LikeMinion>> for BulletBillSpawner {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
