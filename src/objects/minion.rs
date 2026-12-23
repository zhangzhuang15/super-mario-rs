use sdl2::{TimerSubsystem, render::Canvas, video::Window};

use crate::{
    cfg::{CFG, GAME_HEIGHT, GAME_WIDTH},
    enums::{ChunkState, Direction},
    event::Event,
    map::{Map, MapResource},
    music_manager::MusicManager,
    player::Player,
};

pub trait LikeMinion {
    fn update(
        &mut self,
        map: &mut Map,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
        player: &mut Player,
        cfg: &mut CFG,
        map_resource: &mut MapResource,
    );
    fn draw(
        &mut self,
        canvas: &mut Canvas<Window>,
        map: &mut Map,
        music_manager: &mut MusicManager,
    );
    fn update_y(&mut self, val: i32, map: &mut Map);
    fn update_x(&mut self, map: &mut Map, music_manager: &mut MusicManager);
    fn update_minion(&mut self, map: &mut Map, player: &mut Player) -> bool;
    /// 控制精灵的运动。在这里设置好精灵的运动方向，速度，x位置，y位置
    fn minion_physics(&mut self, map: &mut Map, player: &mut Player);
    fn collision_effect(&mut self);
    /// 一些精灵被kill退场时，不是一下子从屏幕消失，在这个函数内设置好
    /// 对应的属性，实现过渡退场
    fn minion_death_animation(&mut self);
    /// 精灵碰撞到超级马里奥，要做的事情。比如设置minion_state，在绘制地图
    /// 的时候，跳过对精灵的绘制，完成精灵被 kill 退场的效果；当然还有其他的动作，
    /// 比如给乌龟设置好属性，在画面呈现缩进龟壳的效果
    fn collision_with_player(
        &mut self,
        top: bool,
        map: &mut Map,
        player: &mut Player,
        time_system: &TimerSubsystem,
        music_manager: &mut MusicManager,
        cfg: &mut CFG,
        map_resource: &mut MapResource,
        event: &mut Event,
    );
    /// 精灵被kill的时候，会奖励用户分数，这些分数要在什么位置画出来，就由这个函数
    /// 决定。比如当马里奥踩死三角蘑菇怪后，要在蘑菇怪的正头上显示分数100
    fn points(&mut self, points: i32, map: &mut Map, player: &mut Player);
    fn collision_with_another_unit(&mut self);
    fn lock_minion(&mut self, time_system: &TimerSubsystem);
    fn set_minion_state(
        &mut self,
        minion_state: i32,
        time_system: &TimerSubsystem,
        player: &mut Player,
        map: &mut Map,
        music_manager: &mut MusicManager,
    );
    fn set_on_another_minion(&mut self, val: bool);
    fn set_move_direction(&mut self, move_direction: Direction);
    fn get_power_up(&self) -> bool;
    fn get_block_id(&self) -> i32;
    fn collise_only_with_player(&self) -> bool;
    fn get_xy(&self) -> (f32, f32);
    fn get_dead_time(&self) -> i32;
    fn get_hit_box(&self) -> (i32, i32);
    fn get_kill_other_units(&self) -> bool;
    fn get_move_speed(&self) -> i32;
    fn get_minion_spawned(&self) -> bool;
    fn get_minion_state(&self) -> i32;
    fn get_move_direction(&self) -> Direction;
}

pub struct Minion {
    pub minion_state: i32,

    pub kill_other_units: bool,

    pub block_id: i32,
    pub xy: (f32, f32),
    pub hit_box_xy: (i32, i32),

    pub minion_spawned: bool,
    pub collision_only_with_player: bool,

    pub dead_time: i32,

    pub on_another_minion: bool,

    // ----- true = LEFT, false = RIGHT
    pub move_direction: Direction,
    pub move_speed: i32,

    pub jump_state: i32,

    pub start_jump_speed: f32,
    pub current_jump_speed: f32,
    pub jump_distance: f32,

    pub current_jump_distance: f32,
    pub current_falling_speed: f32,
}

impl Default for Minion {
    fn default() -> Self {
        Minion {
            minion_state: 0,
            kill_other_units: false,
            block_id: 0,
            xy: (0f32, 0f32),
            hit_box_xy: (32, 32),
            minion_spawned: false,
            collision_only_with_player: false,
            dead_time: -1,
            on_another_minion: false,
            move_direction: Direction::Left,
            move_speed: 1,
            jump_state: 0,
            start_jump_speed: 6.65f32,
            current_jump_speed: 0f32,
            jump_distance: 0f32,
            current_jump_distance: 0f32,
            current_falling_speed: 2.2f32,
        }
    }
}

impl Minion {
    pub fn set_xy(&mut self, xy: (f32, f32)) {
        self.xy = xy;
    }

    pub fn spawn(&mut self, map: &Map) {
        let x_plus_hit_box = self.xy.0 + self.hit_box_xy.0 as f32;
        let map_left_edge = -map.x;
        let map_right_edge = -map.x + GAME_WIDTH as f32;

        if self.xy.0 >= map_left_edge && self.xy.0 <= map_right_edge {
            self.minion_spawned = true;
        } else if x_plus_hit_box >= map_left_edge && x_plus_hit_box <= map_right_edge {
            self.minion_spawned = true;
        }
    }

    pub fn physics_state1(&mut self, map: &mut Map) {
        self.update_y(-self.current_jump_speed as i32, map);
        self.current_jump_distance += self.current_jump_speed.floor();
        self.current_jump_speed *= if self.current_jump_distance / self.jump_distance > 0.75f32 {
            0.972f32
        } else {
            0.986f32
        };

        if self.current_jump_speed < 2.5f32 {
            self.current_jump_speed = 2.5f32;
        }

        if self.jump_distance <= self.current_jump_distance {
            self.jump_state = 2;
        }
    }

    pub fn physics_state2(&mut self, map: &mut Map) {
        self.current_falling_speed *= 1.06f32;

        if self.current_falling_speed > self.start_jump_speed {
            self.current_falling_speed = self.start_jump_speed;
        }

        self.update_y(self.current_falling_speed as i32, map);
        self.jump_state = 2;

        if self.xy.1 >= GAME_HEIGHT as f32 {
            self.minion_state = -1;
        }
    }

    pub fn start_jump(&mut self, height: i32) {
        self.jump_state = 1;
        self.current_jump_speed = self.start_jump_speed;
        self.jump_distance = (32 * height + 16) as f32;
        self.current_jump_distance = 0f32;
    }

    pub fn reset_jump(&mut self) {
        self.jump_state = 0;
        self.current_falling_speed = 2.7f32;
    }
}

impl LikeMinion for Minion {
    fn set_move_direction(&mut self, move_direction: Direction) {
        self.move_direction = move_direction;
    }

    fn get_move_direction(&self) -> Direction {
        self.move_direction
    }

    fn get_minion_state(&self) -> i32 {
        self.minion_state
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
    }

    fn draw(
        &mut self,
        _canvas: &mut Canvas<Window>,
        _map: &mut Map,
        _music_manager: &mut MusicManager,
    ) {
    }

    fn collision_with_another_unit(&mut self) {}

    fn collision_with_player(
        &mut self,
        _top: bool,
        _map: &mut Map,
        _player: &mut Player,
        _time_system: &TimerSubsystem,
        _music_manager: &mut MusicManager,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
        _event: &mut Event,
    ) {
    }

    fn lock_minion(&mut self, _time_system: &TimerSubsystem) {}

    fn get_power_up(&self) -> bool {
        true
    }

    fn minion_physics(&mut self, map: &mut Map, _player: &mut Player) {
        if self.jump_state == 1 {
            self.physics_state1(map);
            return;
        }

        let collision_lb = map.check_collision_lb(
            self.xy.0 as i32 + 2,
            self.xy.1 as i32 + 2,
            self.hit_box_xy.1,
            true,
        );
        let collision_rb = map.check_collision_rb(
            self.xy.0 as i32 - 2,
            self.xy.1 as i32 + 2,
            self.hit_box_xy.0,
            self.hit_box_xy.1,
            true,
        );

        if !collision_lb && !collision_rb && !self.on_another_minion {
            self.physics_state2(map);
        } else {
            self.jump_state = 0;
            self.on_another_minion = false;
        }
    }

    fn update_minion(&mut self, map: &mut Map, player: &mut Player) -> bool {
        if self.minion_spawned {
            self.minion_physics(map, player);
        } else {
            self.spawn(map);
        }

        self.minion_spawned
    }

    fn set_minion_state(
        &mut self,
        minion_state: i32,
        _time_system: &TimerSubsystem,
        player: &mut Player,
        map: &mut Map,
        music_manager: &mut MusicManager,
    ) {
        self.minion_state = minion_state;
        if self.minion_state == -2 {
            self.dead_time = 16;
            self.xy.1 -= (self.hit_box_xy.1 / 4) as f32;
            self.points(200, map, player);
            self.collision_only_with_player = true;
            music_manager.play_chunk(ChunkState::SHOT);
        }
    }

    fn collision_effect(&mut self) {
        if self.minion_spawned {
            self.move_direction = match self.move_direction {
                Direction::Left => Direction::Right,
                Direction::Right => Direction::Left,
                _ => panic!("minion has wrong direction, neither Left nor Right"),
            };
        }
    }

    fn update_x(&mut self, map: &mut Map, music_manager: &mut MusicManager) {
        match self.move_direction {
            Direction::Left => {
                let collision_lb = map.check_collision_lb(
                    self.xy.0 as i32 - self.move_speed,
                    self.xy.1 as i32 - 2,
                    self.hit_box_xy.1,
                    true,
                );
                let collision_lt = map.check_collision_lt(
                    self.xy.0 as i32 - self.move_speed,
                    self.xy.1 as i32 + 2,
                    true,
                );

                if collision_lb || collision_lt {
                    self.move_direction = Direction::Right;

                    if self.kill_other_units
                        && self.xy.0 > -map.x - 64f32
                        && self.xy.0 < GAME_WIDTH as f32 - map.x + 64f32 + self.hit_box_xy.0 as f32
                    {
                        music_manager.play_chunk(ChunkState::BLOCKHIT);
                    }
                } else {
                    self.xy.0 -= if self.jump_state == 0 {
                        self.move_speed as f32
                    } else {
                        self.move_speed as f32 / 2f32
                    };
                }
            }
            Direction::Right => {
                let collision_rb = map.check_collision_rb(
                    self.xy.0 as i32 + self.move_speed,
                    self.xy.1 as i32 - 2,
                    self.hit_box_xy.0,
                    self.hit_box_xy.1,
                    true,
                );
                let collision_rt = map.check_collision_rt(
                    self.xy.0 as i32 + self.move_speed,
                    self.xy.1 as i32 + 2,
                    self.hit_box_xy.0,
                    true,
                );

                if collision_rb || collision_rt {
                    self.move_direction = Direction::Left;
                    if self.kill_other_units
                        && self.xy.0 > -map.x - 64f32
                        && self.xy.0 < GAME_WIDTH as f32 - map.x + 64f32 + self.hit_box_xy.0 as f32
                    {
                        music_manager.play_chunk(ChunkState::BLOCKHIT);
                    }
                } else {
                    self.xy.0 += if self.jump_state == 0 {
                        self.move_speed as f32
                    } else {
                        self.move_speed as f32 / 2f32
                    };
                }
            }
            _ => panic!("minion has wrong direction, neither left nor right"),
        };

        if (self.xy.0 as i32) < -self.hit_box_xy.0 {
            self.minion_state = -1;
        }
    }

    fn update_y(&mut self, val: i32, map: &mut Map) {
        if val > 0 {
            let collision_lb = map.check_collision_lb(
                self.xy.0 as i32 + 2,
                self.xy.1 as i32 + val,
                self.hit_box_xy.1,
                true,
            );
            let collision_rb = map.check_collision_rb(
                self.xy.0 as i32 - 2,
                self.xy.1 as i32 + val,
                self.hit_box_xy.0,
                self.hit_box_xy.1,
                true,
            );
            if !collision_lb && !collision_rb {
                self.xy.1 += val as f32;
            } else {
                if self.jump_state == 1 {
                    self.jump_state = 2;
                }
                self.update_y(val - 1, map);
            }
        }

        if val < 0 {
            let collision_lt =
                map.check_collision_lt(self.xy.0 as i32 + 2, self.xy.1 as i32 + val, true);
            let collision_rt = map.check_collision_rt(
                self.xy.0 as i32 - 2,
                self.xy.1 as i32 + val,
                self.hit_box_xy.0,
                true,
            );

            if !collision_lt && !collision_rt {
                self.xy.1 += val as f32;
            } else {
                if self.jump_state == 1 {
                    self.jump_state = 2;
                }
                self.update_y(val + 1, map);
            }
        }

        if (self.xy.1 as i32) % 2 == 1 {
            self.xy.1 += 1f32;
        }
    }

    fn minion_death_animation(&mut self) {
        self.xy.0 += match self.move_direction {
            Direction::Left => -1.5f32,
            Direction::Right => 1.5f32,
            _ => panic!("minion has wrong direction, neither left nor right"),
        };

        self.xy.1 += match self.dead_time {
            time if time > 8 => -2f32,
            3..8 => 2f32,
            _ => 8.5f32,
        };

        if self.dead_time > 0 {
            self.dead_time -= 1;
        }

        if self.xy.1 > GAME_HEIGHT as f32 {
            self.minion_state = -1;
        }
    }

    fn points(&mut self, points: i32, map: &mut Map, player: &mut Player) {
        map.add_points(
            self.xy.0 as i32 + 7,
            self.xy.1 as i32,
            format!("{}", points * player.combo_points),
            8,
            16,
        );

        player.set_score(player.score + (points * player.combo_points) as u32);
        player.increase_combo_points();
    }

    fn get_block_id(&self) -> i32 {
        self.block_id
    }

    fn collise_only_with_player(&self) -> bool {
        self.collision_only_with_player
    }

    fn get_dead_time(&self) -> i32 {
        self.dead_time
    }

    fn get_hit_box(&self) -> (i32, i32) {
        self.hit_box_xy
    }

    fn get_kill_other_units(&self) -> bool {
        self.kill_other_units
    }

    fn get_minion_spawned(&self) -> bool {
        self.minion_spawned
    }

    fn get_move_speed(&self) -> i32 {
        self.move_speed
    }

    fn get_xy(&self) -> (f32, f32) {
        self.xy
    }

    fn set_on_another_minion(&mut self, val: bool) {
        self.on_another_minion = val;
    }
}
