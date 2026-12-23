use sdl2::TimerSubsystem;

use crate::{
    cfg::{CFG, GAME_HEIGHT},
    enums::Direction,
    event::Event,
    map::{Map, MapResource},
    music_manager::MusicManager,
    objects::{LikeMinion, Minion},
    player::Player,
};

pub struct Plant {
    waiting: bool,
    time: u32,
    lock_plant: bool,
    length: i32,
    xy: (i32, i32),
    minion: Minion,
}

impl Plant {
    pub fn from(
        x: i32,
        y: i32,
        block_id: i32,
        map: &mut Map,
        time_system: &TimerSubsystem,
    ) -> Self {
        let mut minion = Minion::default();
        minion.xy = (x as f32, y as f32);
        minion.hit_box_xy = (28, 38);
        minion.block_id = block_id;

        Plant {
            waiting: true,
            time: time_system.ticks(),
            lock_plant: false,
            length: 50,
            xy: (map.get_block_id_x(x), map.get_block_id_y(y)),
            minion,
        }
    }
}

impl LikeMinion for Plant {
    fn collision_effect(&mut self) {}

    fn collision_with_another_unit(&mut self) {
        self.minion.collision_with_another_unit();
    }

    fn collision_with_player(
        &mut self,
        _top: bool,
        map: &mut Map,
        player: &mut crate::player::Player,
        _time_system: &TimerSubsystem,
        music_manager: &mut crate::music_manager::MusicManager,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        if player.star_effect {
            self.minion.minion_state = -1;
            self.points(200, map, player);
        } else {
            map.player_death(true, false, player, music_manager, event);
        }
    }

    fn draw(
        &mut self,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        map: &mut Map,
        _music_manager: &mut crate::music_manager::MusicManager,
    ) {
        let x_offset = (self.minion.xy.0 + map.x - 2f32) as i32;
        let y_offset = (self.minion.xy.1 - 6f32) as i32;

        let cimg = map
            .get_minion_block_mut(self.minion.block_id)
            .borrow_sprite_mut()
            .get_current_texture();
        cimg.draw_with_offset_rotate(canvas, x_offset, y_offset, false);

        for i in 0..3 {
            for j in 0..2 {
                let block_id = map.get_map_block(self.xy.0 + j, self.xy.1 - i).block_id;
                let x_offset = (self.xy.0 + j) * 32 + map.x as i32;
                let y_offset = GAME_HEIGHT as i32 - 32 * (self.xy.1 - i) - 16;
                map.get_block_mut(block_id).draw(canvas, x_offset, y_offset);
            }
        }
    }

    fn get_power_up(&self) -> bool {
        self.minion.get_power_up()
    }

    fn lock_minion(&mut self, time_system: &TimerSubsystem) {
        match self.minion.move_direction {
            Direction::Left => {
                self.minion.xy.0 += (50 - self.length) as f32;
            }
            Direction::Right => {
                self.minion.xy.0 += self.length as f32;
            }
            _ => {}
        };
        self.minion.move_direction = Direction::Left;
        self.length = 50;
        self.lock_plant = true;
        self.waiting = true;
        self.time = time_system.ticks();
    }

    fn minion_death_animation(&mut self) {
        self.minion.minion_death_animation();
    }

    fn minion_physics(&mut self, _map: &mut Map, _player: &mut Player) {}

    fn points(&mut self, points: i32, map: &mut Map, player: &mut crate::player::Player) {
        self.minion.points(points, map, player);
    }

    fn set_minion_state(
        &mut self,
        minion_state: i32,
        _time_system: &TimerSubsystem,
        player: &mut crate::player::Player,
        map: &mut Map,
        _music_manager: &mut MusicManager,
    ) {
        if self.minion.minion_state < 0 {
            self.minion.minion_state = -1;
            self.points(200, map, player);
        } else {
            self.minion.minion_state = minion_state;
        }
    }

    fn update(
        &mut self,
        map: &mut Map,
        _music_manager: &mut crate::music_manager::MusicManager,
        time_system: &TimerSubsystem,
        player: &mut Player,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        let offset = player.x - map.x;
        self.lock_plant = offset >= self.minion.xy.0 - 48f32
            && offset <= self.minion.xy.0 + self.minion.hit_box_xy.1 as f32 + 48f32;

        if self.waiting {
            match self.minion.move_direction {
                Direction::Left => {
                    if !self.lock_plant && self.time + 1000 <= time_system.ticks() {
                        self.waiting = false;
                    } else if self.lock_plant {
                        self.time = time_system.ticks();
                    }
                }
                Direction::Right => {
                    if self.time + 985 <= time_system.ticks() {
                        self.waiting = false;
                    }
                }
                _ => panic!("plant has wrong direction, neither left nor right"),
            };
            return;
        }

        match self.minion.move_direction {
            Direction::Left => {
                if self.length > 0 {
                    self.minion.xy.1 -= 1f32;
                    self.length -= 1;
                } else {
                    self.minion.move_direction = Direction::Right;
                    self.length = 50;
                    self.waiting = true;
                    self.time = time_system.ticks();
                }
                return;
            }
            _ => {}
        };

        if self.length > 0 {
            self.minion.xy.1 += 1f32;
            self.length -= 1;
        } else if !self.lock_plant {
            self.minion.move_direction = Direction::Left;
            self.length = 50;
            self.waiting = true;
            self.time = time_system.ticks();
        }
    }

    fn update_minion(&mut self, map: &mut Map, player: &mut Player) -> bool {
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

impl Into<Box<dyn LikeMinion>> for Plant {
    fn into(self) -> Box<dyn LikeMinion> {
        Box::new(self)
    }
}
