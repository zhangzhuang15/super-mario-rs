use sdl2::TimerSubsystem;
use sdl2::libc::rand;
use sdl2::render::{Canvas, TextureCreator};
use sdl2::video::{Window, WindowContext};

use crate::cfg::{BIG_X, BIG_Y, CFG, GAME_HEIGHT, MAX_MOVE_L, SMALL_X, SMALL_Y};
use crate::enums::{ChunkState, Direction, JumpState, MusicState};
use crate::event::Event;
use crate::map::{Map, MapResource};
use crate::menu_manager::MenuManager;
use crate::music_manager::MusicManager;
use crate::objects::Platform;
use crate::sprite::Sprite;

pub struct Player<'a> {
    /// 超级玛丽的多个动作，每个Sprite代表一套动作，
    /// 比如1个Sprite表示跳起，1个Sprite表示跑步
    mario: Vec<Sprite<'a>>,
    /// 当前是第几个动作
    sprite_id: i32,
    ///
    move_animation_time: u32,
    /// 玩家的x坐标
    pub x: f32,
    /// 玩家的y坐标
    pub y: f32,
    /// 玩家有多少条命
    pub life: i32,
    /// 玩家是否处于无敌状态
    pub unkillable: bool,
    /// 玩家是否处于星星状态
    pub star_effect: bool,
    /// 无敌状态持续多少帧
    unkillable_time_frame_id: i32,
    ///
    unkillable_frame_id: i32,
    /// 是否要执行超级玛丽缩小动画
    in_level_down_animation: bool,
    ///
    in_level_down_animation_frame_id: i32,
    /// 玩家得了多少分
    ///
    /// 吃金币、杀怪、升旗，都能涨分
    pub score: u32,
    /// 玩家捡到到少个金币
    pub coins: u32,
    /// 连续得分，比如连续踩死蘑菇怪，期间不碰地
    pub combo_points: i32,
    /// 连击特效持续多少帧
    frame_id: i32,
    /// 超级玛丽的等级
    pub power_lvl: i32,

    /// 是否要执行超级玛丽变大/变小的动画
    pub in_level_animation: bool,
    ///
    in_level_animation_frame_id: i32,
    /// 超级玛丽朝哪个方向
    pub move_direction: Direction,
    /// 超级玛丽是否在运动
    pub moving: bool,
    /// 超级玛丽是否准备改变方向，如快速奔跑里的急刹车反跑
    pub change_move_direction: bool,
    /// 超级玛丽下一个运动方向
    new_move_direction: Direction,
    /// 超级玛丽最大运动速度
    current_max_move: i32,
    /// 移动速度
    pub move_speed: i32,
    /// 超级玛丽最近一次运动的时间点，用ticks数衡量的
    time_passed: u32,
    /// 超级玛丽是否下蹲
    pub squat: bool,
    /// 超级玛丽在哪个移动的平台上，平台也是一个Sprite
    on_platform_id: i32,
    /// 跳跃状况
    pub jump_state: JumpState,
    /// 超级玛丽初始起跳速度
    start_jump_speed: f32,
    /// 超级玛丽当前跳跃的速度
    current_jump_speed: f32,
    /// 超级玛丽最多能跳多高
    jump_distance: f32,
    /// 超级玛丽现在跳了多少距离
    current_jump_distance: f32,
    /// 超级玛丽当前下落速度
    current_falling_speed: f32,
    /// 超级玛丽是否踩在弹簧上跳跃
    spring_jump: bool,

    ///
    next_bubble_time: u32,
    /// 落地动画持续时间
    next_fall_frame_id: i32,
    /// 发射火球冷却时间
    next_fireball_frame_id: i32,
}

impl<'a> Player<'a> {
    pub fn new() -> Self {
        Player {
            mario: Vec::new(),
            sprite_id: 0,
            move_animation_time: 0,
            x: 0.0,
            y: 0.0,
            life: 0,
            unkillable: false,
            star_effect: false,
            unkillable_time_frame_id: 0,
            unkillable_frame_id: 0,
            in_level_down_animation: false,
            in_level_down_animation_frame_id: 0,
            score: 0,
            coins: 0,
            combo_points: 0,
            frame_id: 0,
            power_lvl: 0,
            in_level_animation: false,
            in_level_animation_frame_id: 0,
            move_direction: Direction::Left,
            moving: false,
            change_move_direction: false,
            new_move_direction: Direction::Left,
            current_max_move: 0,
            move_speed: 0,
            time_passed: 0,
            squat: false,
            on_platform_id: 0,
            jump_state: JumpState::Stay,
            start_jump_speed: 0.0,
            current_jump_speed: 0.0,
            jump_distance: 0.0,
            current_jump_distance: 0.0,
            current_falling_speed: 0.0,
            spring_jump: false,
            next_bubble_time: 0,
            next_fall_frame_id: 0,
            next_fireball_frame_id: 0,
        }
    }

    pub fn from(
        creator: &'a TextureCreator<WindowContext>,
        time_system: &TimerSubsystem,
        x: f32,
        y: f32,
    ) -> Self {
        let mut player = Player::new();
        player.x = x;
        player.y = y;
        player.life = 1000;
        player.sprite_id = 1;
        player.combo_points = 1;
        player.current_max_move = 4;
        player.on_platform_id = -1;
        player.start_jump_speed = 7.65;
        player.current_falling_speed = 2.7;
        player.next_fireball_frame_id = 8;
        player.time_passed = time_system.ticks();

        struct Config {
            info: &'static str,
            frame_name: &'static str,
            delay: Vec<u32>,
            rotate: bool,
        }
        impl Into<Config> for (&'static str, &'static str, Vec<u32>, bool) {
            fn into(self) -> Config {
                Config {
                    info: self.0,
                    frame_name: self.1,
                    delay: self.2,
                    rotate: self.3,
                }
            }
        }

        let configs = [
            (
                "sprite加载完成: 小超级马力死亡",
                "mario/mario_death",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 小超级马力站立",
                "mario/mario",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 小超级马力移动0",
                "mario/mario_move0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 小超级马力移动1",
                "mario/mario_move1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 小超级马力移动2",
                "mario/mario_move2",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 小超级马力跳起",
                "mario/mario_jump",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 小超级马力刹车",
                "mario/mario_st",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 小超级马力站立",
                "mario/mario",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 小超级马力水下移动",
                "mario/mario_underwater0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 小超级马力水下移动1",
                "mario/mario_underwater1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 小超级马力水下停止",
                "mario/mario_end",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 小超级马力水下停止1",
                "mario/mario_end1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 大超级马力站立",
                "mario/mario1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 大超级马力移动",
                "mario/mario1_move0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 大超级马力移动1",
                "mario/mario1_move1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 大超级马力移动2",
                "mario/mario1_move2",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 大超级马力跳起",
                "mario/mario1_jump",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 大超级马力刹车",
                "mario/mario1_st",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 大超级马力蹲下",
                "mario/mario1_squat",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 大超级马力水下移动",
                "mario/mario1_underwater0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 大超级马力水下移动1",
                "mario/mario1_underwater1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 大超级马力水下停止",
                "mario/mario1_end",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 大超级马力水下停止1",
                "mario/mario1_end1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 发火球的大超级马力站立",
                "mario/mario2",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 发火球的大超级马力移动",
                "mario/mario2_move0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 发火球的大超级马力移动1",
                "mario/mario2_move1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 发火球的大超级马力移动2",
                "mario/mario2_move2",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 发火球的大超级马力跳起",
                "mario/mario2_jump",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 发火球的大超级马力刹车",
                "mario/mario2_st",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 发火球的大超级马力蹲下",
                "mario/mario2_squat",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 发火球的大超级马力水下移动",
                "mario/mario2_underwater0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 发火球的大超级马力水下移动1",
                "mario/mario2_underwater1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 发火球的大超级马力水下停止",
                "mario/mario2_end",
                vec![0],
                true,
            ),
            (
                "sprite加载完成: 发火球的大超级马力水下停止1",
                "mario/mario2_end1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的路易吉站立",
                "mario/mario2s",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的路易吉移动",
                "mario/mario2s_move0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的路易吉移动1",
                "mario/mario2s_move1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的路易吉移动2",
                "mario/mario2s_move2",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的路易吉跳起",
                "mario/mario2s_jump",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的路易吉刹车",
                "mario/mario2s_st",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的路易吉下蹲",
                "mario/mario2s_squat",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的路易吉水下移动",
                "mario/mario2s_underwater0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的路易吉水下移动1",
                "mario/mario2s_underwater1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的路易吉水下停止",
                "mario/mario2s_end",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的路易吉水下停止1",
                "mario/mario2s_end1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小路易吉站立",
                "mario/mario_s0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小路易吉移动",
                "mario/mario_s0_move0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小路易吉移动1",
                "mario/mario_s0_move1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小路易吉移动2",
                "mario/mario_s0_move2",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小路易吉跳起",
                "mario/mario_s0_jump",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小路易吉刹车",
                "mario/mario_s0_st",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小路易吉站立",
                "mario/mario_s0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小路易吉水下移动",
                "mario/mario_s0_underwater0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小路易吉水下移动1",
                "mario/mario_s0_underwater1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小路易吉水下停止",
                "mario/mario_s0_end",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小路易吉水下停止1",
                "mario/mario_s0_end1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的小马里奥站立",
                "mario/mario_s1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的小马里奥移动",
                "mario/mario_s1_move0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的小马里奥移动1",
                "mario/mario_s1_move1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的小马里奥移动2",
                "mario/mario_s1_move2",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的小马里奥跳起",
                "mario/mario_s1_jump",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的小马里奥刹车",
                "mario/mario_s1_st",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的小马里奥站立",
                "mario/mario_s1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的小马里奥水下移动",
                "mario/mario_s1_underwater0",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的小马里奥水下移动1",
                "mario/mario_s1_underwater1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的小马里奥水下停止",
                "mario/mario_s1_end",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：发火球的小马里奥水下停止1",
                "mario/mario_s1_end1",
                vec![0],
                true,
            ),
            (
                "sprite加载完成：小马里奥吃完蘑菇半长高的样子",
                "mario/mario_lvlup",
                vec![0],
                true,
            ),
        ];

        player.mario = configs
            .into_iter()
            .map(|tuple| tuple.into())
            .map(|config: Config| {
                let sprite = Sprite::from(
                    creator,
                    vec![config.frame_name],
                    config.delay,
                    config.rotate,
                );

                #[cfg(debug_assertions)]
                println!("{}", config.info);

                sprite
            })
            .collect();

        player
    }

    pub fn update_x(
        &mut self,
        map: &mut Map,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
        cfg: &mut CFG,
        time_system: &TimerSubsystem,
        x_offset: i32,
    ) {
        self.check_collision_bot(
            map,
            map_resource,
            music_manager,
            event,
            time_system,
            x_offset,
            0,
        );
        self.check_collision_center(
            map,
            map_resource,
            music_manager,
            event,
            time_system,
            x_offset,
            0,
        );

        // 这里防止超级马里奥朝右运动的时候穿过其他精灵，比如下水管
        if x_offset > 0 {
            let x_val = (self.x - map.x) as i32 + x_offset;
            let collision_rb = map.check_collision_rb(
                x_val,
                self.y as i32 - 2,
                self.hit_box_x(),
                self.hit_box_y(),
                true,
            );
            let collision_rt =
                map.check_collision_rt(x_val, self.y as i32 + 2, self.hit_box_x(), true);
            let collision_rc = map.check_collision_rc(
                x_val,
                self.y as i32,
                self.hit_box_x(),
                self.hit_box_y() / 2,
                true,
            );
            let result = if self.power_lvl == 0 {
                true
            } else {
                !collision_rc
            };
            if !collision_rb && !collision_rt && result {
                if self.x >= 416f32 && map.move_map {
                    map.moving_map(
                        self,
                        map_resource,
                        music_manager,
                        event,
                        cfg,
                        time_system,
                        -x_offset,
                    );
                } else {
                    self.x += x_offset as f32;
                }
            } else {
                self.update_x(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    x_offset - 1,
                );
                if self.move_speed > 1 && self.jump_state.is_stay() {
                    self.move_speed -= 1;
                }
            }
            return;
        }

        // 这里防止超级马里奥朝左运动的时候穿过其他精灵，比如下水管
        if x_offset < 0 {
            let x_val = (self.x - map.x) as i32 + x_offset;
            let collision_lb =
                map.check_collision_lb(x_val, self.y as i32 - 2, self.hit_box_y(), true);
            let collision_lt = map.check_collision_lt(x_val, self.y as i32 + 2, true);
            let collision_lc =
                map.check_collision_lc(x_val, self.y as i32, self.hit_box_y() / 2, true);

            let result = if self.power_lvl == 0 {
                true
            } else {
                !collision_lc
            };
            if !collision_lb && !collision_lt && result {
                if self.x <= 192f32 && map.x != 0f32 && map.move_map && cfg.can_move_backward {
                    map.moving_map(
                        self,
                        map_resource,
                        music_manager,
                        event,
                        cfg,
                        time_system,
                        -x_offset,
                    );
                } else if self.x - map.x + x_offset as f32 >= 0f32 && self.x >= 0f32 {
                    self.x += x_offset as f32;
                } else if cfg.can_move_backward && self.x >= 0f32 {
                    self.update_x(
                        map,
                        map_resource,
                        music_manager,
                        event,
                        cfg,
                        time_system,
                        x_offset + 1,
                    );
                }
            } else {
                self.update_x(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    x_offset + 2,
                );
                if self.move_speed > 1 && self.jump_state.is_stay() {
                    self.move_speed -= 1;
                }
            }
        }
    }

    fn do_inner_job_in_update_y(
        &mut self,
        map: &mut Map,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
        cfg: &mut CFG,
        time_system: &TimerSubsystem,
        y_offset: i32,
        left: bool,
        right: bool,
    ) {
        if !self.jump_state.is_up() {
            self.update_y(
                map,
                map_resource,
                music_manager,
                event,
                cfg,
                time_system,
                y_offset + 1,
            );
            return;
        }

        if !left && right {
            let (x, y) = self.get_block_rt(map, self.x - map.x, self.y + y_offset as f32);
            let block_id = map.get_map_block(x, y).block_id;
            if map.get_block(block_id).visible {
                if map.block_use(
                    x,
                    y,
                    block_id,
                    0,
                    self,
                    map_resource,
                    music_manager,
                    event,
                    time_system,
                ) {
                    self.jump_state = JumpState::Down;
                } else {
                    self.y += y_offset as f32;
                }
                self.update_y(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    y_offset + 1,
                );
                return;
            }

            let val = ((self.x - map.x) as i32 + self.hit_box_x()) % 32;
            if val <= 8 {
                self.update_x(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    -val,
                );
                self.update_y(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    y_offset + 1,
                );
                return;
            }

            if map.get_block(block_id).using {
                if map.block_use(
                    x,
                    y,
                    block_id,
                    0,
                    self,
                    map_resource,
                    music_manager,
                    event,
                    time_system,
                ) {
                    self.jump_state = JumpState::Down;
                } else {
                    self.y += y_offset as f32;
                }
                self.update_y(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    y_offset + 1,
                );
                return;
            }

            self.jump_state = JumpState::Down;
            self.update_y(
                map,
                map_resource,
                music_manager,
                event,
                cfg,
                time_system,
                y_offset + 1,
            );
            return;
        }

        if left && !right {
            let (x, y) = self.get_block_lt(map, self.x - map.x, self.y + y_offset as f32);
            let block_id = map.get_map_block(x, y).block_id;
            if map.get_block(block_id).visible {
                if map.block_use(
                    x,
                    y,
                    block_id,
                    0,
                    self,
                    map_resource,
                    music_manager,
                    event,
                    time_system,
                ) {
                    self.jump_state = JumpState::Down;
                } else {
                    self.y += y_offset as f32;
                }
                self.update_y(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    y_offset + 1,
                );
                return;
            }

            let val = ((self.x - map.x) as i32 + self.hit_box_x()) % 32;
            if val >= 24 {
                self.update_x(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    32 - val,
                );
                self.update_y(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    y_offset + 1,
                );
                return;
            }

            if map.get_block(block_id).using {
                if map.block_use(
                    x,
                    y,
                    block_id,
                    0,
                    self,
                    map_resource,
                    music_manager,
                    event,
                    time_system,
                ) {
                    self.jump_state = JumpState::Down;
                } else {
                    self.y += y_offset as f32;
                }
                self.update_y(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    y_offset + 1,
                );
                return;
            }

            self.jump_state = JumpState::Down;
            self.update_y(
                map,
                map_resource,
                music_manager,
                event,
                cfg,
                time_system,
                y_offset + 1,
            );
            return;
        }

        let val1 = (self.x - map.x) as i32 + self.hit_box_x();
        let val2 = (self.x - map.x) as i32;
        if val1 % 32 > 32 - val2 % 32 {
            let (x, y) = self.get_block_rt(map, self.x - map.x, self.y + y_offset as f32);
            let block_id = map.get_map_block(x, y).block_id;
            if map.get_block(block_id).using {
                if map.block_use(
                    x,
                    y,
                    block_id,
                    0,
                    self,
                    map_resource,
                    music_manager,
                    event,
                    time_system,
                ) {
                    self.jump_state = JumpState::Down;
                }
            } else {
                self.jump_state = JumpState::Down;
            }
            self.update_y(
                map,
                map_resource,
                music_manager,
                event,
                cfg,
                time_system,
                y_offset + 1,
            );
            return;
        }

        let (x, y) = self.get_block_lt(map, self.x - map.x, self.y + y_offset as f32);
        let block_id = map.get_map_block(x, y).block_id;
        if map.get_block(block_id).using {
            if map.block_use(
                x,
                y,
                block_id,
                0,
                self,
                map_resource,
                music_manager,
                event,
                time_system,
            ) {
                self.jump_state = JumpState::Down;
            }
        } else {
            self.jump_state = JumpState::Down;
        }
        self.update_y(
            map,
            map_resource,
            music_manager,
            event,
            cfg,
            time_system,
            y_offset + 1,
        );
    }

    pub fn update_y(
        &mut self,
        map: &mut Map,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
        cfg: &mut CFG,
        time_system: &TimerSubsystem,
        y_offset: i32,
    ) {
        if y_offset > 0 {
            let left = map.check_collision_lb(
                (self.x - map.x) as i32 + 2,
                self.y as i32 + y_offset,
                self.hit_box_y(),
                true,
            );
            let right = map.check_collision_rb(
                (self.x - map.x) as i32 - 2,
                self.y as i32 + y_offset,
                self.hit_box_x(),
                self.hit_box_y(),
                true,
            );
            if !left && !right {
                self.y += y_offset as f32;
            } else {
                if self.jump_state.is_down() {
                    self.jump_state = JumpState::Stay;
                }
                self.update_y(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    y_offset - 1,
                );
            }
        }

        if y_offset < 0 {
            let left = map.check_collision_lt(
                (self.x - map.x) as i32 + 2,
                self.y as i32 + y_offset,
                false,
            );
            let right = map.check_collision_rt(
                (self.x - map.x) as i32 - 2,
                self.y as i32 + y_offset,
                self.hit_box_x(),
                false,
            );
            let collision_1 =
                map.check_collision_with_platform(self.x as i32, self.y as i32, 0, 0, map_resource);
            let collision_2 = map.check_collision_with_platform(
                self.x as i32,
                self.y as i32,
                self.hit_box_x(),
                0,
                map_resource,
            );

            if collision_1 >= 0 || collision_2 >= 0 {
                self.jump_state = JumpState::Down;
            } else if !left && !right {
                self.y += y_offset as f32;
            } else {
                self.do_inner_job_in_update_y(
                    map,
                    map_resource,
                    music_manager,
                    event,
                    cfg,
                    time_system,
                    y_offset,
                    left,
                    right,
                );
            }
        }

        if (self.y as i32) % 2 == 1 {
            self.y += 1f32;
        }

        if !map.in_event && self.y - self.hit_box_y() as f32 > GAME_HEIGHT as f32 {
            map.player_death(false, true, self, music_manager, event);
            self.y -= 80f32;
        }
    }

    pub fn update(
        &mut self,
        map: &mut Map,
        time_system: &TimerSubsystem,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
        cfg: &mut CFG,
    ) {
        self.player_physics(map, map_resource, music_manager, event, cfg, time_system);
        self.move_player(time_system, map, map_resource, music_manager, event, cfg);

        if self.frame_id > 0 {
            self.frame_id -= 1;
        } else if self.combo_points > 1 {
            self.combo_points -= 1;
        }

        if self.power_lvl == 2 {
            if self.next_fireball_frame_id > 0 {
                self.next_fireball_frame_id -= 1;
            }
        }

        if self.in_level_down_animation {
            if self.in_level_down_animation_frame_id > 0 {
                self.in_level_down_animation_frame_id -= 1;
            } else {
                self.unkillable = false;
            }
        }
    }

    pub fn player_physics(
        &mut self,
        map: &mut Map,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
        cfg: &mut CFG,
        time_system: &TimerSubsystem,
    ) {
        if !map.underwater {
            'outer: {
                match self.jump_state {
                    JumpState::Up => {
                        self.update_y(
                            map,
                            map_resource,
                            music_manager,
                            event,
                            cfg,
                            time_system,
                            -self.current_jump_speed as i32,
                        );
                        self.current_jump_distance += self.current_jump_speed.floor();
                        let val = self.current_jump_distance / self.jump_distance;
                        self.current_jump_speed *= if val > 0.75f32 { 0.972f32 } else { 0.986f32 };
                        self.current_jump_speed = self.current_jump_speed.max(2.5f32);
                        if !cfg.key_space && self.current_jump_distance > 64f32 && !self.spring_jump
                        {
                            self.jump_distance = 16f32;
                            self.current_jump_distance = 0f32;
                            self.current_jump_speed = 2.5f32;
                        }

                        if self.jump_distance <= self.current_jump_distance {
                            self.jump_state = JumpState::Down;
                        }
                    }
                    _ => {
                        if self.on_platform_id == -1 {
                            self.on_platform_id = map.check_collision_with_platform(
                                self.x as i32,
                                self.y as i32,
                                self.hit_box_x(),
                                self.hit_box_y(),
                                map_resource,
                            );
                            if self.on_platform_id >= 0 {
                                let collision_lb = map.check_collision_lb(
                                    (self.x - map.x) as i32 + 2,
                                    self.y as i32 + 2,
                                    self.hit_box_y(),
                                    true,
                                );
                                let collision_rb = map.check_collision_rb(
                                    (self.x - map.x) as i32 - 2,
                                    self.y as i32 + 2,
                                    self.hit_box_x(),
                                    self.hit_box_y(),
                                    true,
                                );
                                if collision_lb || collision_rb {
                                    self.on_platform_id = -1;
                                    self.reset_jump();
                                } else {
                                    let ref mut platform =
                                        map_resource.platform[self.on_platform_id as usize];
                                    self.y = (platform.get_y() - self.hit_box_y()) as f32;
                                    self.reset_jump();
                                    platform.turn_on();
                                }
                            }
                        } else {
                            self.on_platform_id = map.check_collision_with_platform(
                                self.x as i32,
                                self.y as i32,
                                self.hit_box_x(),
                                self.hit_box_y(),
                                map_resource,
                            );
                        }

                        if self.on_platform_id >= 0 {
                            let collision_lb = map.check_collision_lb(
                                (self.x - map.x) as i32 + 2,
                                self.y as i32 + 2,
                                self.hit_box_y(),
                                true,
                            );
                            let collision_rb = map.check_collision_rb(
                                (self.x - map.x) as i32 - 2,
                                self.y as i32 + 2,
                                self.hit_box_x(),
                                self.hit_box_y(),
                                true,
                            );
                            if collision_lb || collision_rb {
                                self.on_platform_id = -1;
                                self.reset_jump();
                            } else {
                                let mut platform = std::mem::replace(
                                    &mut map_resource.platform[self.on_platform_id as usize],
                                    Platform::default(),
                                );
                                let seesaw_platform_id = platform.seesaw_platform_id;
                                let mut seesaw_platform = std::mem::replace(
                                    &mut map_resource.platform[seesaw_platform_id as usize],
                                    Platform::default(),
                                );
                                self.y += platform.get_move_y() as f32;
                                platform.move_y(&mut seesaw_platform, map_resource);
                                map.set_x(map.x - platform.get_move_x());
                                self.jump_state = JumpState::Stay;
                                map_resource.platform[self.on_platform_id as usize] = platform;
                                map_resource.platform[seesaw_platform_id as usize] =
                                    seesaw_platform;
                            };
                            break 'outer;
                        }

                        let collision_lb = map.check_collision_lb(
                            (self.x - map.x) as i32 + 2,
                            self.y as i32 + 2,
                            self.hit_box_y(),
                            true,
                        );
                        let collision_rb = map.check_collision_rb(
                            (self.x - map.x) as i32 - 2,
                            self.y as i32 + 2,
                            self.hit_box_x(),
                            self.hit_box_y(),
                            true,
                        );

                        if !collision_lb && !collision_rb {
                            if self.next_fall_frame_id > 0 {
                                self.next_fall_frame_id -= 1;
                            } else {
                                self.current_falling_speed *= 1.05f32;

                                if self.current_falling_speed > self.start_jump_speed {
                                    self.current_falling_speed = self.start_jump_speed;
                                }

                                self.update_y(
                                    map,
                                    map_resource,
                                    music_manager,
                                    event,
                                    cfg,
                                    time_system,
                                    self.current_falling_speed as i32,
                                );
                            }
                            self.jump_state = JumpState::Down;
                            self.set_mario_sprite_id(5);
                            break 'outer;
                        }

                        if self.jump_state.is_down() {
                            self.reset_jump();
                            break 'outer;
                        }

                        self.check_collision_bot(
                            map,
                            map_resource,
                            music_manager,
                            event,
                            time_system,
                            0,
                            0,
                        );
                        break 'outer;
                    }
                };
            }
            return;
        }

        if self.next_bubble_time + 685 < time_system.ticks() {
            let rand_value = (unsafe { rand() }, unsafe { rand() }, unsafe { rand() });

            let x = (self.x - map.x) as i32
                + if self.move_direction.is_left() {
                    self.hit_box_x() - rand_value.0 % 8
                } else {
                    rand_value.1 % 8
                };
            map.add_bubble(x, self.y as i32 + 4);
            self.next_bubble_time = time_system.ticks() + (rand_value.2 % 715) as u32;
        }

        'outer: {
            match self.jump_state {
                JumpState::Up => {
                    if self.y as i32 > GAME_HEIGHT as i32 - 12 * 32 - 16 {
                        self.update_y(
                            map,
                            map_resource,
                            music_manager,
                            event,
                            cfg,
                            time_system,
                            -2,
                        );
                        self.current_jump_distance += 2f32;
                        self.swim_animation(time_system);

                        if self.jump_distance <= self.current_jump_distance {
                            self.jump_state = JumpState::Down;
                            self.current_jump_distance = 0f32;
                            self.next_fall_frame_id = 4;
                        }
                        break 'outer;
                    }
                    self.jump_state = JumpState::Down;
                    self.next_fall_frame_id = 14;
                    self.current_jump_distance = 0f32;
                    break 'outer;
                }
                _ => {
                    let collision_lb = map.check_collision_lb(
                        (self.x - map.x) as i32 + 2,
                        self.y as i32 + 2,
                        self.hit_box_y(),
                        true,
                    );
                    let collision_rb = map.check_collision_rb(
                        (self.x - map.x) as i32 - 2,
                        self.y as i32 + 2,
                        self.hit_box_x(),
                        self.hit_box_y(),
                        true,
                    );

                    if !collision_lb && !collision_rb {
                        if self.next_fall_frame_id > 0 {
                            self.next_fall_frame_id -= 1;
                        } else {
                            if self.current_jump_distance < 32f32 {
                                self.update_y(
                                    map,
                                    map_resource,
                                    music_manager,
                                    event,
                                    cfg,
                                    time_system,
                                    1,
                                );

                                self.current_jump_distance += 1f32;
                            } else {
                                self.update_y(
                                    map,
                                    map_resource,
                                    music_manager,
                                    event,
                                    cfg,
                                    time_system,
                                    2,
                                );
                            }
                        }

                        self.jump_state = JumpState::Down;
                        self.swim_animation(time_system);
                        break 'outer;
                    }

                    if self.jump_state.is_down() {
                        self.reset_jump();
                    }
                }
            };
        }
    }

    pub fn move_player(
        &mut self,
        time_system: &TimerSubsystem,
        map: &mut Map,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
        cfg: &mut CFG,
    ) {
        if self.moving && !self.change_move_direction && (!self.squat || self.power_lvl == 0) {
            if self.move_speed > self.current_max_move {
                self.move_speed -= 1;
            } else if time_system.ticks() as i32 - (100 + 35 * self.move_speed)
                >= self.time_passed as i32
                && self.move_speed < self.current_max_move
            {
                self.move_speed += 1;
                self.time_passed = time_system.ticks();
            } else if self.move_speed == 0 {
                self.move_speed = 1;
            }
        } else {
            if time_system.ticks() as i32
                - (50
                    + 15 * (self.current_max_move - self.move_speed)
                        * (if self.squat && self.power_lvl > 0 {
                            6
                        } else {
                            1
                        }))
                > self.time_passed as i32
                && self.move_speed != 0
            {
                self.move_speed -= 1;
                self.time_passed = time_system.ticks();
                if self.jump_state.is_stay() && !map.underwater {
                    self.set_mario_sprite_id(6);
                }
            }

            if self.change_move_direction && self.move_speed <= 1 {
                self.move_direction = self.new_move_direction;
                self.change_move_direction = false;
                self.moving = true;
            }
        }

        if self.move_speed > 0 {
            self.update_x(
                map,
                map_resource,
                music_manager,
                event,
                cfg,
                time_system,
                self.move_speed * (if self.move_direction.is_left() { 1 } else { -1 }),
            );

            // ----- SPRITE ANIMATION
            if map.underwater {
                self.swim_animation(time_system);
            } else if !self.change_move_direction && self.jump_state.is_stay() && self.moving {
                self.move_animation(time_system);
            }
        } else if self.jump_state.is_stay() {
            self.set_mario_sprite_id(1);
            self.update_x(map, map_resource, music_manager, event, cfg, time_system, 0);
        } else {
            self.update_x(map, map_resource, music_manager, event, cfg, time_system, 0);
        }

        if self.squat && !map.underwater && self.power_lvl > 0 {
            self.set_mario_sprite_id(7);
        }
    }

    pub fn hit_box_y(&self) -> i32 {
        if self.power_lvl == 0 {
            SMALL_Y
        } else if self.squat {
            44
        } else {
            BIG_Y
        }
    }

    pub fn hit_box_x(&self) -> i32 {
        if self.power_lvl == 0 { SMALL_X } else { BIG_X }
    }

    pub fn get_block_rt(&self, map: &Map, x: f32, y: f32) -> (i32, i32) {
        map.get_block_id(x as i32 + self.hit_box_x() - 1, y as i32)
    }

    pub fn get_block_rb(&self, map: &Map, x: f32, y: f32) -> (i32, i32) {
        map.get_block_id(
            x as i32 + self.hit_box_x() - 1,
            y as i32 + 2 + self.hit_box_y(),
        )
    }

    pub fn get_block_lt(&self, map: &Map, x: f32, y: f32) -> (i32, i32) {
        map.get_block_id(x as i32 + 1, y as i32)
    }

    pub fn get_block_lb(&self, map: &Map, x: f32, y: f32) -> (i32, i32) {
        map.get_block_id(x as i32 + 1, y as i32 + self.hit_box_y() + 2)
    }

    pub fn get_block_lc(&self, map: &Map, x: f32, y: f32) -> (i32, i32) {
        map.get_block_id(x as i32 - 1, y as i32 + self.hit_box_y() / 2)
    }

    pub fn get_block_rc(&self, map: &Map, x: f32, y: f32) -> (i32, i32) {
        map.get_block_id(
            x as i32 + 1 + self.hit_box_x(),
            y as i32 + self.hit_box_y() / 2,
        )
    }

    pub fn check_collision_bot(
        &mut self,
        map: &mut Map,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
        time_system: &TimerSubsystem,
        x: i32,
        y: i32,
    ) {
        let position = self.get_block_lb(map, self.x - map.x + x as f32, self.y + y as f32);
        let map_level = map.get_map_block(position.0, position.1);
        let block = map.get_block(map_level.block_id);

        if block.using {
            map.block_use(
                position.0,
                position.1,
                block.block_id,
                1,
                self,
                map_resource,
                music_manager,
                event,
                time_system,
            );
        }

        let position = self.get_block_rb(map, self.x - map.x + x as f32, self.y + y as f32);
        let map_level = map.get_map_block(position.0, position.1);
        let block = map.get_block(map_level.block_id);

        if block.using {
            map.block_use(
                position.0,
                position.1,
                block.block_id,
                1,
                self,
                map_resource,
                music_manager,
                event,
                time_system,
            );
        }
    }

    pub fn check_collision_center(
        &mut self,
        map: &mut Map,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
        time_system: &TimerSubsystem,
        x_offset: i32,
        y_offset: i32,
    ) {
        if self.power_lvl == 0 {
            let (x, y) = self.get_block_lc(
                map,
                self.x - map.x + x_offset as f32,
                self.y + y_offset as f32,
            );
            let block_id = map.get_map_block(x, y).block_id;
            if map.get_block(block_id).using {
                map.block_use(
                    x,
                    y,
                    block_id,
                    2,
                    self,
                    map_resource,
                    music_manager,
                    event,
                    time_system,
                );
            }

            let (x, y) = self.get_block_rc(
                map,
                self.x - map.x + x_offset as f32,
                self.y + y_offset as f32,
            );
            let block_id = map.get_map_block(x, y).block_id;
            if map.get_block(block_id).using {
                map.block_use(
                    x,
                    y,
                    block_id,
                    2,
                    self,
                    map_resource,
                    music_manager,
                    event,
                    time_system,
                );
            }
            return;
        }

        let (x, y) = self.get_block_lc(
            map,
            self.x - map.x + x_offset as f32,
            self.y + y_offset as f32 + if self.power_lvl > 0 { 16f32 } else { 0f32 },
        );
        let block_id = map.get_map_block(x, y).block_id;
        if map.get_block(block_id).using {
            map.block_use(
                x,
                y,
                block_id,
                2,
                self,
                map_resource,
                music_manager,
                event,
                time_system,
            );
        }

        let (x, y) = self.get_block_rc(
            map,
            self.x - map.x + x_offset as f32,
            self.y + y_offset as f32 + if self.power_lvl > 0 { 16f32 } else { 0f32 },
        );
        let block_id = map.get_map_block(x, y).block_id;
        if map.get_block(block_id).using {
            map.block_use(
                x,
                y,
                block_id,
                2,
                self,
                map_resource,
                music_manager,
                event,
                time_system,
            );
        }

        let (x, y) = self.get_block_lc(
            map,
            self.x - map.x + x_offset as f32,
            self.y + y_offset as f32 - if self.power_lvl > 0 { 16f32 } else { 0f32 },
        );
        let block_id = map.get_map_block(x, y).block_id;
        if map.get_block(block_id).using {
            map.block_use(
                x,
                y,
                block_id,
                2,
                self,
                map_resource,
                music_manager,
                event,
                time_system,
            );
        }

        let (x, y) = self.get_block_rc(
            map,
            self.x - map.x + x_offset as f32,
            self.y + y_offset as f32 - if self.power_lvl > 0 { 16f32 } else { 0f32 },
        );
        let block_id = map.get_map_block(x, y).block_id;
        if map.get_block(block_id).using {
            map.block_use(
                x,
                y,
                block_id,
                2,
                self,
                map_resource,
                music_manager,
                event,
                time_system,
            );
        }
    }

    pub fn set_x(&mut self, x: f32) {
        self.x = x;
    }

    pub fn set_y(&mut self, y: f32) {
        self.y = y;
    }

    pub fn set_coins(&mut self, coins: i32) {
        self.coins = coins as u32;
    }

    pub fn set_score(&mut self, score: u32) {
        self.score = score;
    }

    pub fn set_nums_of_lives(&mut self, nums_of_live: i32) {
        self.life = nums_of_live;
    }

    pub fn set_move_direction(&mut self, direction: Direction) {
        self.move_direction = direction;
    }

    pub fn set_mario_sprite_id(&mut self, id: i32) {
        self.sprite_id = id + 11 * self.power_lvl;
    }

    pub fn set_star_effect(&mut self, val: bool, music_manager: &mut MusicManager) {
        if val && self.star_effect != val {
            music_manager.play_the_music(MusicState::STAR);
        }
        self.star_effect = val;
        self.unkillable = val;
        self.unkillable_frame_id = 0;
        self.unkillable_time_frame_id = 550;
    }

    pub fn set_spring_jump(&mut self, val: bool) {
        self.spring_jump = val;
    }

    pub fn set_current_jump_speed(&mut self, val: f32) {
        self.current_jump_speed = val;
    }

    /// 调整马里奥的蹲下状态，并调整马里奥的y坐标，防止马里奥
    /// 在蹲下的时候穿模到地面里边，或者在站起来之后，双脚
    /// 穿模到地面里边
    pub fn set_squat(&mut self, val: bool, map: &Map) {
        if val && self.squat != val {
            if self.power_lvl > 0 {
                self.y += 20f32;
            }
            self.squat = val;
        } else if self.squat != val && !map.underwater {
            if self.power_lvl > 0 {
                self.y -= 20f32;
            }
            self.squat = val;
        }
    }

    pub fn set_change_move_direction(&mut self) {
        self.change_move_direction = true;
        self.new_move_direction = match self.move_direction {
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
            _ => panic!("wrong direction"),
        };
    }

    pub fn set_power_lvl(
        &mut self,
        power_lvl: i32,
        music_manager: &mut MusicManager,
        map: &mut Map,
    ) {
        let x = (self.x - map.x + (self.hit_box_x() / 2) as f32) as i32;
        let y = self.y as i32 + 16;
        if power_lvl > 2 {
            self.life += 1;
            map.add_points(x, y, "1UP".to_string(), 10, 14);
            music_manager.play_chunk(ChunkState::ONEUP);
            return;
        }

        if self.power_lvl < power_lvl {
            music_manager.play_chunk(ChunkState::MUSHROOMMEAT);
            self.set_score(self.score + 1000);
            map.add_points(x, y, "1000".to_string(), 8, 16);
            self.in_level_animation = true;
            self.in_level_animation_frame_id = 0;
            self.in_level_down_animation = false;
            self.in_level_down_animation_frame_id = 0;
            self.power_lvl = power_lvl;
            return;
        }

        if self.power_lvl > 0 {
            music_manager.play_chunk(ChunkState::SHRINK);
            self.in_level_down_animation = true;
            // 加入缩小的过渡动画，180帧，避免瞬间缩小
            self.in_level_down_animation_frame_id = 180;
            self.in_level_animation = true;
            self.in_level_animation_frame_id = 0;
            self.power_lvl = 0;
            self.unkillable = true;
        }
    }

    pub fn reset_run(&mut self) {
        self.current_max_move = MAX_MOVE_L;
    }

    pub fn reset_move(&mut self) {
        self.move_speed -= 1;
        self.moving = false;
    }

    pub fn reset_jump(&mut self) {
        self.jump_state = JumpState::Stay;
        self.jump_distance = 0f32;
        self.current_jump_distance = 0f32;
        self.current_falling_speed = 2.7f32;
        self.next_fall_frame_id = 0;
        self.spring_jump = false;
    }

    pub fn reset_power_lvl(&mut self) {
        self.power_lvl = 0;
        self.sprite_id = 1;
    }

    pub fn set_next_fall_frame_id(&mut self, val: i32) {
        self.next_fall_frame_id = val;
    }

    pub fn add_coin(&mut self) {
        self.coins += 1;
        self.score += 100;
    }

    pub fn compute_mario_sprite_id(
        &mut self,
        menu_manager: &MenuManager,
        music_manager: &mut MusicManager,
        map: &mut Map,
        event: &mut Event,
    ) -> i32 {
        if !self.star_effect
            || self.in_level_animation
            || !menu_manager.current_game_state.is_game()
        {
            return self.sprite_id;
        }

        if self.unkillable_time_frame_id <= 0 {
            self.star_effect = false;
            self.unkillable = false;
        }

        if self.unkillable_time_frame_id == 35 {
            music_manager.change_music(map, event, true, true);
        }

        self.unkillable_frame_id += 1;
        self.unkillable_time_frame_id -= 1;

        if self.unkillable_time_frame_id < 90 {
            if self.unkillable_frame_id < 5 {
                return match self.power_lvl {
                    2 => self.sprite_id,
                    val if val < 1 => self.sprite_id + 44,
                    _ => self.sprite_id + 11,
                };
            }
            if self.unkillable_frame_id < 10 {
                return match self.power_lvl {
                    2 => self.sprite_id + 11,
                    val if val < 1 => self.sprite_id + 55,
                    _ => self.sprite_id + 22,
                };
            }
            self.unkillable_frame_id = 0;
            return self.sprite_id;
        }

        if self.unkillable_frame_id < 20 {
            return match self.power_lvl {
                2 => self.sprite_id,
                val if val < 1 => self.sprite_id + 44,
                _ => self.sprite_id + 11,
            };
        }
        if self.unkillable_frame_id < 40 {
            return match self.power_lvl {
                2 => self.sprite_id + 11,
                val if val < 1 => self.sprite_id + 55,
                _ => self.sprite_id + 22,
            };
        }
        self.unkillable_frame_id = 0;

        return self.sprite_id;
    }

    pub fn start_jump(
        &mut self,
        height: i32,
        map: &mut Map,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
    ) {
        self.current_jump_speed = self.start_jump_speed;
        self.jump_distance = (32 * height) as f32 + 24f32;
        self.current_jump_distance = 0f32;

        if map.underwater {
            if self.jump_state.is_stay() {
                self.move_animation_time = time_system.ticks();
                self.set_mario_sprite_id(8);
                self.swim_animation(time_system);
            }
            music_manager.play_chunk(ChunkState::SWIM);
        } else {
            self.set_mario_sprite_id(5);
        }

        if height > 1 {
            if self.power_lvl == 0 {
                music_manager.play_chunk(ChunkState::JUMP);
            } else {
                music_manager.play_chunk(ChunkState::JUMPBIG);
            }
        }

        self.jump_state = JumpState::Up;
    }

    pub fn start_run(
        &mut self,
        map: &mut Map,
        music_manager: &mut MusicManager,
        map_resource: &mut MapResource,
    ) {
        self.current_max_move = MAX_MOVE_L + if map.underwater { 0 } else { 2 };
        self.create_fireball(map, music_manager, map_resource);
    }

    pub fn jump(
        &mut self,
        map: &mut Map,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
    ) {
        if map.underwater {
            self.start_jump(1, map, music_manager, time_system);
            self.next_bubble_time -= 65;
        } else if self.jump_state.is_stay() {
            self.start_jump(4, map, music_manager, time_system);
        }
    }

    pub fn move_animation(&mut self, time_system: &TimerSubsystem) {
        let now = time_system.ticks();
        if now - 65 + (self.move_speed as u32) * 4 > self.move_animation_time {
            self.move_animation_time = time_system.ticks();
            if self.sprite_id >= 4 + 11 * self.power_lvl {
                self.set_mario_sprite_id(2);
            } else {
                self.sprite_id += 1;
            }
        }
    }

    fn power_up_animation_if_lvl_is_1(&mut self) {
        loop {
            if self.in_level_animation_frame_id % 15 < 5 {
                self.sprite_id = 1;
                if self.in_level_animation_frame_id != 0
                    && self.in_level_animation_frame_id % 15 == 0
                {
                    self.y += 32f32;
                    self.x += 4f32;
                }
                break;
            }

            if self.in_level_animation_frame_id % 15 < 10 {
                self.sprite_id = 67;
                if self.in_level_animation_frame_id % 15 == 5 {
                    self.y -= 16f32;
                    self.x -= 3f32;
                }
                break;
            }

            self.sprite_id = 12;
            if self.in_level_animation_frame_id % 15 == 10 {
                self.y -= 16f32;
                self.x -= 1f32;
            }
            break;
        }

        self.in_level_animation_frame_id += 1;
        if self.in_level_animation_frame_id > 59 {
            self.in_level_animation = false;
            if !self.jump_state.is_stay() {
                self.set_mario_sprite_id(5);
            }
        }
    }

    fn power_up_animation_if_lvl_is_2(&mut self) {
        self.sprite_id = self.sprite_id % 11
            + if self.in_level_animation_frame_id % 10 < 5 {
                22
            } else {
                33
            };
        self.in_level_animation_frame_id += 1;
        if self.in_level_animation_frame_id > 59 {
            self.in_level_animation = false;
            if !self.jump_state.is_stay() {
                self.set_mario_sprite_id(5);
            }
            self.sprite_id = self.sprite_id % 11 + 22;
        }
    }

    fn power_up_animation_if_lvl_down(&mut self) {
        loop {
            if self.in_level_animation_frame_id % 15 < 5 {
                self.sprite_id = 15;
                if self.in_level_animation_frame_id != 0
                    && self.in_level_animation_frame_id % 15 == 0
                {
                    self.y += 16f32;
                    self.x -= 4f32;
                }
                break;
            }

            if self.in_level_animation_frame_id % 15 < 10 {
                self.sprite_id = 67;
                if self.in_level_animation_frame_id % 15 == 5 {
                    self.y += 16f32;
                    self.x += 1f32;
                }
                break;
            }

            self.sprite_id = 1;
            if self.in_level_animation_frame_id % 15 == 10 {
                self.y -= 32f32;
                self.x += 3f32;
            }
            break;
        }

        self.in_level_animation_frame_id += 1;
        if self.in_level_animation_frame_id > 59 {
            self.in_level_animation = false;
            self.y += 32f32;
            if !self.jump_state.is_stay() {
                self.set_mario_sprite_id(5);
            }
        }
    }

    pub fn power_up_animation(&mut self) {
        if self.in_level_down_animation {
            self.power_up_animation_if_lvl_down();
            return;
        }

        if self.power_lvl == 1 {
            self.power_up_animation_if_lvl_is_1();
            return;
        }

        if self.power_lvl == 2 {
            self.power_up_animation_if_lvl_is_2();
            return;
        }

        self.in_level_animation = false;
    }

    pub fn start_move(&mut self, time_system: &TimerSubsystem, map: &mut Map) {
        self.move_animation_time = time_system.ticks();
        self.time_passed = time_system.ticks();
        self.move_speed = 1;
        self.moving = true;
        if map.underwater {
            self.set_mario_sprite_id(8);
        }
    }

    pub fn stop_move(&mut self) {
        self.move_speed = 0;
        self.moving = false;
        self.change_move_direction = false;
        self.squat = false;
        self.set_mario_sprite_id(1);
    }

    pub fn increase_combo_points(&mut self) {
        self.combo_points += 1;
        self.frame_id = 40;
    }

    pub fn create_fireball(
        &mut self,
        map: &mut Map,
        music_manager: &mut MusicManager,
        map_resource: &mut MapResource,
    ) {
        if self.power_lvl != 2 {
            return;
        }

        if self.next_fireball_frame_id > 0 {
            return;
        }

        let x = (self.x - map.x) as i32
            + if self.move_direction.is_left() {
                self.hit_box_x()
            } else {
                -32
            };
        let y = self.y as i32 + self.hit_box_y() / 2;
        let move_direction = if self.move_direction.is_left() {
            Direction::Right
        } else {
            Direction::Left
        };
        map.add_player_fireball(x, y, move_direction, map_resource);
        self.next_fireball_frame_id = 16;
        music_manager.play_chunk(ChunkState::FIREBALL);
    }

    pub fn swim_animation(&mut self, time_system: &TimerSubsystem) {
        let now = time_system.ticks();
        if now - 105 > self.move_animation_time {
            self.move_animation_time = time_system.ticks();
            if self.sprite_id % 11 == 8 {
                self.set_mario_sprite_id(9);
            } else {
                self.set_mario_sprite_id(8);
            }
        }
    }

    pub fn borrow_sprite_mut(&mut self) -> &mut Sprite<'a> {
        let id = 1 + 11 * self.power_lvl;
        &mut self.mario[id as usize]
    }

    pub fn borrow_sprite(&mut self) -> &Sprite<'a> {
        let id = 1 + 11 * self.power_lvl;
        &self.mario[id as usize]
    }

    pub fn draw(
        &mut self,
        canvas: &mut Canvas<Window>,
        map: &mut Map,
        menu_manager: &MenuManager,
        music_manager: &mut MusicManager,
        event: &mut Event,
    ) {
        loop {
            if !self.in_level_down_animation || map.in_event {
                break;
            }

            let val = match self.in_level_down_animation_frame_id {
                v if v > 120 => 7,
                91..121 => 9,
                61..91 => 11,
                31..61 => 13,
                _ => 14,
            };
            if self.in_level_down_animation_frame_id % 15 < val {
                break;
            }
            return;
        }
        let id = self.compute_mario_sprite_id(menu_manager, music_manager, map, event);
        self.mario[id as usize]
            .get_current_texture()
            .draw_with_offset_rotate(
                canvas,
                self.x as i32,
                self.y as i32 + if map.in_event { 0 } else { 2 },
                self.move_direction.is_right(),
            );
    }
}
