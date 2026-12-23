use sdl2::libc::{rand, srand, time};

use crate::{
    cfg::CFG,
    enums::{ChunkState, Direction},
    event::Event,
    map::{Map, MapResource},
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
};

pub struct Bowser {
    minion: Minion,

    next_jump_frame_id: i32,
    next_fire_frame_id: i32,
    y_fire_start: i32,
    fire_id: i32,
    next_hammer_frame_id: i32,
    nums_of_hammers: i32,
    min_block_id: i32,
    max_block_id: i32,
    move_direction: bool,
    spawn_hammer: bool,
}

impl Bowser {
    pub fn from(x: f32, y: f32, spawn_hammer: bool) -> Self {
        let mut minion = Minion::default();
        minion.xy = (x, y);
        minion.hit_box_xy = (64, 64);
        minion.block_id = 20;
        minion.collision_only_with_player = true;
        minion.minion_spawned = true;

        unsafe {
            srand(time(std::ptr::null_mut()) as u32);
        }

        let rand_value = unsafe { rand() };
        Self {
            minion,
            next_jump_frame_id: 128,
            next_fire_frame_id: 1,
            y_fire_start: y as i32 - 32,
            fire_id: 0,
            next_hammer_frame_id: 128,
            nums_of_hammers: 3 + rand_value % 6,
            min_block_id: x as i32 / 32 - 4,
            max_block_id: x as i32 / 32 + 4,
            move_direction: true,
            spawn_hammer,
        }
    }

    pub fn from_with_default(x: f32, y: f32) -> Self {
        Bowser::from(x, y, false)
    }

    pub fn create_fire(
        &mut self,
        map: &mut Map,
        music_manager: &mut MusicManager,
        map_resource: &mut MapResource,
    ) {
        let rand_value = unsafe { rand() };
        let to_y_pos = self.y_fire_start + 16 * (rand_value % 4 + 1) + 6;
        map.add_fire(
            self.minion.xy.0 - 40f32,
            self.minion.xy.1 + 16f32,
            to_y_pos,
            map_resource,
        );
        music_manager.play_chunk(ChunkState::FIRE);
        self.fire_id += 1;

        if self.fire_id > 2 {
            let rand_value = unsafe { rand() };
            self.next_fire_frame_id += 88 + rand_value % 110;
            self.fire_id = 0;
        }
    }
}

impl LikeMinion for Bowser {
    fn get_minion_state(&self) -> i32 {
        self.minion.minion_state
    }

    fn get_move_direction(&self) -> Direction {
        self.minion.move_direction
    }

    fn set_move_direction(&mut self, move_direction: Direction) {
        self.minion.move_direction = move_direction;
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
        map: &mut Map,
        player: &mut crate::player::Player,
        _time_system: &sdl2::TimerSubsystem,
        music_manager: &mut MusicManager,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        map.player_death(true, false, player, music_manager, event);
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut Map,
        _music_manager: &mut MusicManager,
    ) {
        let rotate = match self.minion.move_direction {
            Direction::Left => false,
            Direction::Right => true,
            _ => panic!("bowser has wrong direction, neither left nor right"),
        };
        let x_offset = (self.minion.xy.0 + map.x) as i32;
        let y_offset = self.minion.xy.1 as i32;
        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();
        cimg.draw_with_offset_rotate(canvas, x_offset, y_offset, rotate);

        if !self.spawn_hammer {
            return;
        }

        match self.minion.move_direction {
            Direction::Left => {
                if self.next_hammer_frame_id <= 24 {
                    map.get_minion_block_mut(61).draw_with_rotate(
                        canvas,
                        x_offset + 4,
                        y_offset - 20,
                        true,
                    );
                }
            }
            _ => {}
        };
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

    fn minion_physics(&mut self, map: &mut Map, _player: &mut crate::player::Player) {
        if self.minion.jump_state == 1 {
            if self.minion.jump_distance <= self.minion.current_jump_distance + 16f32 {
                self.minion.xy.1 -= 1f32;
                self.minion.current_jump_distance += 1f32;
            } else {
                self.minion.xy.1 -= 2f32;
                self.minion.current_jump_distance += 2f32;
            }

            if self.minion.jump_distance <= self.minion.current_jump_distance {
                self.minion.jump_state = 2;
                self.minion.current_jump_distance = 0f32;
            }
            return;
        }

        let x = self.minion.xy.0 as i32 + 2;
        let y = self.minion.xy.1 as i32 + 2;
        let collision_lb = map.check_collision_lb(x, y, self.minion.hit_box_xy.1, true);

        let x = self.minion.xy.0 as i32 - 2;
        let collision_rb = map.check_collision_rb(
            x,
            y,
            self.minion.hit_box_xy.0,
            self.minion.hit_box_xy.1,
            true,
        );

        if !collision_lb && !collision_rb {
            if self.minion.current_jump_distance <= 16f32 {
                self.minion.current_jump_distance += 1f32;
                self.update_y(1, map);
            } else {
                self.update_y(2, map);
            }
        } else {
            self.minion.jump_state = 0;
        }
    }

    fn points(&mut self, points: i32, map: &mut Map, player: &mut crate::player::Player) {
        self.minion.points(points, map, player);
    }

    fn set_minion_state(
        &mut self,
        minion_state: i32,
        time_system: &sdl2::TimerSubsystem,
        player: &mut crate::player::Player,
        map: &mut Map,
        music_manager: &mut MusicManager,
    ) {
        self.minion
            .set_minion_state(minion_state, time_system, player, map, music_manager);
    }

    fn update(
        &mut self,
        map: &mut Map,
        music_manager: &mut MusicManager,
        _time_system: &sdl2::TimerSubsystem,
        player: &mut crate::player::Player,
        _cfg: &mut CFG,
        map_resource: &mut MapResource,
    ) {
        let result = player.x - map.x < self.minion.xy.0 + self.minion.hit_box_xy.0 as f32;
        self.minion.move_direction = if result {
            Direction::Left
        } else {
            Direction::Right
        };

        if map.in_event {
            return;
        }

        if self.next_jump_frame_id < 1 && self.minion.jump_state == 0 {
            self.minion.start_jump(2);
            let rand_value = unsafe { rand() };
            self.next_jump_frame_id = 110 + rand_value % 100;
        } else if self.minion.jump_state == 0 {
            self.next_jump_frame_id -= 1;
        }

        'branch: {
            match self.minion.move_direction {
                Direction::Left => {
                    let rand_value = unsafe { rand() };
                    if rand_value % 275 == 0 {
                        self.move_direction = !self.move_direction;
                    }

                    let val = map.get_block_id_x((player.x - map.x) as i32);
                    if val <= map.map_width / 2 {
                        break 'branch;
                    }

                    match self.next_fire_frame_id {
                        1..30 => {
                            self.minion.block_id = 21;
                            self.next_fire_frame_id -= 1;
                        }
                        v if v < 1 => {
                            self.create_fire(map, music_manager, map_resource);
                            let rand_value = unsafe { rand() };
                            self.next_fire_frame_id = 150 + rand_value % 115;
                        }
                        _ => {
                            self.minion.block_id = 20;
                            self.next_fire_frame_id -= 1;
                        }
                    };
                }
                Direction::Right => {
                    self.move_direction = false;
                }
                _ => {}
            };
        };

        if self.move_direction {
            if map.get_block_id_x(self.minion.xy.0 as i32) <= self.min_block_id {
                self.move_direction = false;
            } else {
                let rand_value = unsafe { rand() };
                self.minion.xy.0 -= if rand_value % 4 == 0 { 0.5f32 } else { 1f32 };
            }
        } else {
            if map.get_block_id_x(self.minion.xy.0 as i32) >= self.max_block_id {
                self.move_direction = true;
            } else {
                let rand_value = unsafe { rand() };
                self.minion.xy.0 += if rand_value % 4 == 0 { 0.5f32 } else { 1f32 };
            }
        }

        'branch2: {
            match self.minion.move_direction {
                Direction::Left => {
                    if !self.spawn_hammer {
                        break 'branch2;
                    }

                    if self.next_hammer_frame_id > 0 {
                        self.next_hammer_frame_id -= 1;
                        break 'branch2;
                    }

                    if self.nums_of_hammers > 0 {
                        self.next_hammer_frame_id = 8;
                        self.nums_of_hammers -= 1;
                        let x = self.minion.xy.0 as i32 + self.minion.hit_box_xy.0 / 4;
                        let y = self.minion.xy.1 as i32 - 18;
                        map.add_hammer(x, y, Direction::Right, map_resource);
                        break 'branch2;
                    }

                    let rand_value = unsafe { rand() };
                    self.next_hammer_frame_id = 45 + rand_value % 55;

                    let rand_value = unsafe { rand() };
                    self.nums_of_hammers = 2 + rand_value % 9;
                }
                _ => {}
            };
        };
    }

    fn update_minion(&mut self, map: &mut Map, player: &mut crate::player::Player) -> bool {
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
}

impl Into<Box<dyn LikeMinion>> for Bowser {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
