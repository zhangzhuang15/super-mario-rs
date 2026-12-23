use sdl2::{
    EventPump, Sdl, TimerSubsystem,
    event::{Event, WindowEvent},
    keyboard::Keycode,
    mouse::MouseButton,
    render::{Canvas, TextureCreator},
    video::{Window, WindowContext},
};

use crate::{
    cfg::{CFG, MIN_FRAME_TIME},
    cimg::CIMG,
    enums::{ChunkState, Direction, GameState},
    map::{Map, MapResource},
    menu_manager::{MenuCompositor, MenuManager},
    player::Player,
    text::Text,
};

use super::music_manager::MusicManager;

pub struct GameManager<'a> {
    pub context: Sdl,
    /// 绘制游戏主体内容，精灵、背景、道具等等
    pub canvas: sdl2::render::Canvas<sdl2::video::Window>,
    /// 事件捕获器，获取游戏运行期间的各种事件，如键盘事件，app事件，鼠标事件
    pub event_pump: sdl2::EventPump,
    /// 时间跟踪器，获取游戏运行期间的时间信息
    pub time_system: sdl2::TimerSubsystem,
    pub music_manager: MusicManager<'a>,
    pub cfg: CFG,
    pub map: Map<'a>,
    pub map_resource: MapResource,
    pub event: crate::event::Event,
    pub menu_compositor: MenuCompositor,
    pub text: Text<'a>,
    pub smb_logo: Option<CIMG<'a>>,
    /// 记录时间戳
    frame_time: u32,
}

impl<'a> GameManager<'a> {
    fn create_context(
        title: &str,
        width: u32,
        height: u32,
    ) -> (
        Sdl,
        Canvas<Window>,
        EventPump,
        MusicManager<'a>,
        TimerSubsystem,
    ) {
        // 创建 sdl 实例： context
        let context = sdl2::init().expect("fail to create sdl context");

        // 创建窗口
        let window = {
            let video_system = context.video().expect("fail to create sdl video system");
            let mut window_builder = video_system.window(title, width, height);
            window_builder.position_centered();
            window_builder.build().expect("fail to create sdl window")
        };

        // 创建canvas，将来往窗口里绘制内容
        let canvas = window
            .into_canvas()
            .accelerated()
            .build()
            .expect("fail to create sdl canvas render");

        // 创建事件捕捉器，监听键盘事件、窗口事件等等
        let event_pump = context.event_pump().expect("fail to create sdl event pump");

        let music_manager = MusicManager::new();

        let time_system = context.timer().expect("fail to create time systemt");

        return (context, canvas, event_pump, music_manager, time_system);
    }

    pub fn new(title: &str, width: u32, height: u32) -> Self {
        let (context, canvas, event_pump, music_manager, time_system) =
            GameManager::create_context(title, width, height);

        GameManager {
            context,
            canvas,
            event_pump,
            time_system,
            music_manager,
            cfg: CFG::default(),
            map: Map::new(),
            frame_time: 0,
            menu_compositor: MenuCompositor::new(),
            map_resource: MapResource::new(),
            event: crate::event::Event::default(),
            text: Text::default(),
            smb_logo: None,
        }
    }

    /// 开始事件循环
    pub fn start_loop(mut self, texture: &'a TextureCreator<WindowContext>) {
        let mut player = Player::from(texture, &self.time_system, 84f32, 368f32);
        let mut menu_manager = MenuManager::from(texture);

        self.smb_logo = Some(CIMG::from("super_mario_bros".to_string(), texture));
        self.text.set_font(texture, "font");
        self.map.load_game_data(texture);
        self.map.load_lvl(&mut self.map_resource, &mut self.event);

        loop {
            if self.cfg.quit_game {
                break;
            }

            // 清空窗口内容
            self.canvas.clear();
            self.frame_time = self.time_system.ticks();
            menu_manager.set_background_color(
                &mut self.canvas,
                &mut self.map,
                &mut self.menu_compositor,
            );

            let _ = self.canvas.fill_rect(None);

            match self.event_pump.poll_event() {
                Some(Event::Quit { .. }) => {
                    #[cfg(debug_assertions)]
                    println!("user close window and quit game");
                    break;
                }
                event => self.react_with_event(event, &mut player, &mut menu_manager),
            };

            self.canvas.present();

            if self.time_system.ticks() - self.frame_time < MIN_FRAME_TIME {
                self.time_system
                    .delay(MIN_FRAME_TIME - (self.time_system.ticks() - self.frame_time));
            }
        }
    }

    fn react_with_event(
        &mut self,
        event: Option<Event>,
        player: &mut Player,
        menu_manager: &mut MenuManager,
    ) {
        match event {
            Some(event) => {
                self.input(event.clone(), menu_manager, player);
                self.mouse_input(event);
            }
            _ => {}
        };

        self.smb_logo.as_mut().and_then(|smb_logo| {
            menu_manager.update(
                &mut self.map,
                smb_logo,
                &mut self.menu_compositor,
                &mut self.music_manager,
                &mut self.map_resource,
                &self.time_system,
                player,
                &mut self.cfg,
                &mut self.event,
            );
            menu_manager.draw(
                &mut self.canvas,
                &mut self.map,
                player,
                smb_logo,
                &mut self.menu_compositor,
                &mut self.music_manager,
                &mut self.text,
                &mut self.cfg,
                &mut self.map_resource,
                &mut self.event,
            );
            Some(())
        });
    }

    fn input(&mut self, event: Event, menu_manager: &mut MenuManager, player: &mut Player) {
        match menu_manager.current_game_state {
            GameState::Game => {
                if self.map.in_event {
                    self.reset_move();
                } else {
                    self.input_player(event, menu_manager, player);
                }
            }
            _ => {
                self.input_menu(event, menu_manager, player);
            }
        };
    }

    fn mouse_input(&mut self, event: Event) {
        match event {
            Event::MouseButtonDown { mouse_btn, .. } => {
                match mouse_btn {
                    MouseButton::Left => {
                        self.cfg.mouse_left_pressed = true;
                    }
                    MouseButton::Right => {
                        self.cfg.mouse_right_pressed = true;
                    }
                    _ => {}
                };
            }
            Event::MouseMotion { x, y, .. } => {
                self.cfg.mouse_x = x;
                self.cfg.mouse_y = y;
            }
            Event::MouseButtonUp { mouse_btn, .. } => {
                match mouse_btn {
                    MouseButton::Left => {
                        self.cfg.mouse_left_pressed = false;
                    }
                    MouseButton::Right => {
                        self.cfg.mouse_right_pressed = false;
                    }
                    _ => {}
                };
            }
            _ => {}
        };
    }

    fn input_player(&mut self, event: Event, menu_manager: &mut MenuManager, player: &mut Player) {
        match event {
            Event::Window { win_event, .. } => match win_event {
                WindowEvent::FocusLost => {
                    // MenuManager::reset_active_option_id(
                    //     GameState::Pause,
                    //     &mut self.menu_compositor.main_menu,
                    //     &mut self.menu_compositor.options_menu,
                    //     &mut self.menu_compositor.pause_menu,
                    // );
                    // menu_manager.set_view_id(GameState::Pause);
                    // self.music_manager.play_chunk(ChunkState::PASUE);
                    // self.music_manager.pause_music();
                }
                _ => {}
            },
            Event::KeyUp { keycode, .. } => {
                match keycode {
                    Some(Keycode::KP_ENTER) | Some(Keycode::RETURN) | Some(Keycode::ESCAPE) => {
                        self.cfg.key_menu_pressed = false;
                    }
                    Some(Keycode::D) => {
                        if self.cfg.first_dir {
                            self.cfg.first_dir = false;
                        }
                        self.cfg.key_d_pressed = false;
                    }
                    Some(Keycode::S) => {
                        player.set_squat(false, &self.map);
                        self.cfg.key_s = false;
                    }
                    Some(Keycode::A) => {
                        if !self.cfg.first_dir {
                            self.cfg.first_dir = true;
                        }

                        self.cfg.key_a_pressed = false;
                    }
                    Some(Keycode::Space) => {
                        self.cfg.key_space = false;
                    }
                    Some(Keycode::LShift) => {
                        if self.cfg.key_shift {
                            player.reset_run();
                            self.cfg.key_shift = false;
                        }
                    }
                    _ => {}
                };
            }
            Event::KeyDown { keycode, .. } => match keycode {
                Some(Keycode::KP_ENTER) | Some(Keycode::RETURN) => {
                    if !self.cfg.key_menu_pressed {
                        menu_manager.enter(
                            &mut self.menu_compositor,
                            &mut self.map,
                            &mut self.map_resource,
                            &mut self.music_manager,
                            &self.time_system,
                            player,
                            &mut self.cfg,
                            &mut self.event,
                        );
                        self.cfg.key_menu_pressed = true;
                    }
                }
                Some(Keycode::ESCAPE) => {
                    if !self.cfg.key_menu_pressed && menu_manager.current_game_state.is_game() {
                        MenuManager::reset_active_option_id(
                            GameState::Pause,
                            &mut self.menu_compositor.main_menu,
                            &mut self.menu_compositor.options_menu,
                            &mut self.menu_compositor.pause_menu,
                        );
                        menu_manager.set_view_id(GameState::Pause);
                        self.music_manager.play_chunk(ChunkState::PASUE);
                        self.music_manager.pause_music();
                        self.cfg.key_menu_pressed = true;
                    }
                }
                Some(Keycode::D) => {
                    self.cfg.key_d_pressed = true;
                    if !self.cfg.key_a_pressed {
                        self.cfg.first_dir = true;
                    }
                }
                Some(Keycode::S) => {
                    if !self.cfg.key_s {
                        self.cfg.key_s = true;
                        if !self.map.underwater && !player.in_level_animation {
                            player.set_squat(true, &self.map);
                        }
                    }
                }
                Some(Keycode::A) => {
                    self.cfg.key_a_pressed = true;
                    if !self.cfg.key_d_pressed {
                        self.cfg.first_dir = false;
                    }
                }
                Some(Keycode::Space) => {
                    if !self.cfg.key_space {
                        player.jump(&mut self.map, &mut self.music_manager, &self.time_system);
                        self.cfg.key_space = true;
                    }
                }
                Some(Keycode::LShift) => {
                    if !self.cfg.key_shift {
                        player.start_run(
                            &mut self.map,
                            &mut self.music_manager,
                            &mut self.map_resource,
                        );
                        self.cfg.key_shift = true;
                    }
                }
                _ => {}
            },
            _ => {}
        };

        if self.cfg.key_a_pressed {
            if !player.moving
                && !self.cfg.first_dir
                && !player.change_move_direction
                && !player.squat
            {
                player.start_move(&self.time_system, &mut self.map);
                player.set_move_direction(Direction::Right);
            } else if !self.cfg.key_d_pressed
                && player.move_speed > 0
                && self.cfg.first_dir != player.move_direction.is_left()
            {
                player.set_change_move_direction();
            }
        }

        if self.cfg.key_d_pressed {
            if !player.moving
                && self.cfg.first_dir
                && !player.change_move_direction
                && !player.squat
            {
                player.start_move(&self.time_system, &mut self.map);
                player.set_move_direction(Direction::Left);
            } else if !self.cfg.key_a_pressed
                && player.move_speed > 0
                && self.cfg.first_dir != player.move_direction.is_left()
            {
                player.set_change_move_direction();
            }
        }

        if player.moving && !self.cfg.key_a_pressed && !self.cfg.key_d_pressed {
            player.reset_move();
        }
    }

    fn input_menu(&mut self, event: Event, menu_manager: &mut MenuManager, player: &mut Player) {
        match event {
            Event::KeyDown { keycode, .. } => {
                match keycode {
                    Some(Keycode::S) | Some(Keycode::DOWN) => {
                        if !self.cfg.key_menu_pressed {
                            menu_manager.key_pressed(
                                2,
                                &mut self.menu_compositor,
                                &mut self.music_manager,
                                &self.time_system,
                                &mut self.map,
                            );
                            self.cfg.key_menu_pressed = true;
                        }
                    }
                    Some(Keycode::W) | Some(Keycode::UP) => {
                        if !self.cfg.key_menu_pressed {
                            const UP: i32 = 0;
                            menu_manager.key_pressed(
                                UP,
                                &mut self.menu_compositor,
                                &mut self.music_manager,
                                &self.time_system,
                                &mut self.map,
                            );
                            self.cfg.key_menu_pressed = true;
                        }
                    }
                    Some(Keycode::KP_ENTER) | Some(Keycode::RETURN) => {
                        if !self.cfg.key_menu_pressed {
                            menu_manager.enter(
                                &mut self.menu_compositor,
                                &mut self.map,
                                &mut self.map_resource,
                                &mut self.music_manager,
                                &self.time_system,
                                player,
                                &mut self.cfg,
                                &mut self.event,
                            );
                            self.cfg.key_menu_pressed = true;
                        }
                    }
                    Some(Keycode::ESCAPE) => {
                        if !self.cfg.key_menu_pressed {
                            menu_manager.escape(
                                &mut self.menu_compositor,
                                &mut self.music_manager,
                                &mut self.map,
                                &mut self.map_resource,
                                player,
                                &mut self.event,
                            );
                            self.cfg.key_menu_pressed = true;
                        }
                    }
                    Some(Keycode::LEFT) | Some(Keycode::D) => {
                        if !self.cfg.key_menu_pressed {
                            menu_manager.key_pressed(
                                3,
                                &mut self.menu_compositor,
                                &mut self.music_manager,
                                &self.time_system,
                                &mut self.map,
                            );
                            self.cfg.key_menu_pressed = true;
                        }
                    }
                    Some(Keycode::RIGHT) | Some(Keycode::A) => {
                        if !self.cfg.key_menu_pressed {
                            menu_manager.key_pressed(
                                1,
                                &mut self.menu_compositor,
                                &mut self.music_manager,
                                &self.time_system,
                                &mut self.map,
                            );
                            self.cfg.key_menu_pressed = true;
                        }
                    }
                    _ => {}
                };
            }
            Event::KeyUp { keycode, .. } => match keycode {
                Some(Keycode::S) | Some(Keycode::DOWN) => {
                    self.cfg.key_menu_pressed = false;
                }
                Some(Keycode::W) | Some(Keycode::UP) => {
                    self.cfg.key_menu_pressed = false;
                }
                Some(Keycode::KP_ENTER) | Some(Keycode::RETURN) => {
                    self.cfg.key_menu_pressed = false;
                }
                Some(Keycode::ESCAPE) => {
                    self.cfg.key_menu_pressed = false;
                }
                Some(Keycode::LEFT) | Some(Keycode::D) => {
                    self.cfg.key_menu_pressed = false;
                }
                Some(Keycode::RIGHT) | Some(Keycode::A) => {
                    self.cfg.key_menu_pressed = false;
                }
                _ => {}
            },
            _ => {}
        };
    }

    fn reset_move(&mut self) {
        self.cfg.key_a_pressed = false;
        self.cfg.key_d_pressed = false;
    }
}
