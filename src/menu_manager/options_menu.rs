use sdl2::{rect::Rect, render::BlendMode, sys::SDL_KeyCode};

use crate::{
    cfg::CFG,
    enums::{ChunkState, GameState},
    event::Event,
    map::{Map, MapResource},
    menu_manager::{Menu, MenuManager, MenuOption, menu::LikeMenu},
    music_manager::MusicManager,
    player::Player,
};

pub struct OptionsMenu {
    menu: Menu,

    r_rect: Rect,
    r_set_key_rect: Rect,
    r_volumn_bg: Rect,
    r_volumn: Rect,

    in_set_key: bool,
    reset_set_key: bool,
    escape_to_main_menu: bool,
}

impl OptionsMenu {
    pub fn new() -> Self {
        let mut menu = Menu::default();
        menu.menu_options.push(MenuOption::from("VOLUME", 73, 65));
        menu.menu_options.push(MenuOption::from("LEFT", 73, 89));
        menu.menu_options.push(MenuOption::from("DOWN", 73, 113));
        menu.menu_options.push(MenuOption::from("RIGHT", 73, 137));
        menu.menu_options.push(MenuOption::from("JUMP", 73, 161));
        menu.menu_options.push(MenuOption::from("RUN", 73, 185));
        menu.menu_options
            .push(MenuOption::from("CAN MOVE BACKWARD", 73, 209));
        menu.menu_options
            .push(MenuOption::from("MAIN MENU", 73, 257));
        menu.num_of_menu_options = menu.menu_options.len() as i32;

        Self {
            menu,
            r_rect: (58i32, 48i32, 403u32, 324u32).into(),
            r_set_key_rect: (75i32, 284i32, 369u32, 71u32).into(),
            r_volumn_bg: (185i32, 65i32, 200u32, 16u32).into(),
            r_volumn: (185i32, 65i32, 100u32, 16u32).into(),
            in_set_key: false,
            reset_set_key: false,
            escape_to_main_menu: true,
        }
    }

    pub fn set_escape_to_main_menu(&mut self, val: bool) {
        self.escape_to_main_menu = val;
    }

    pub fn update_volume_rect(&mut self, music_manager: &MusicManager) {
        self.r_volumn.x = music_manager.volume * 2;
    }

    pub fn enter(
        &mut self,
        music_manager: &mut MusicManager,
        cfg: &mut CFG,
        map: &mut Map,
        map_resource: &mut MapResource,
        player: &mut Player,
        menu_manager: &mut MenuManager,
        event: &mut Event,
    ) {
        match self.menu.active_menu_option {
            0 => {
                music_manager.play_chunk(ChunkState::COIN);
            }
            1 | 2 | 3 | 4 | 5 => {
                self.in_set_key = true;
            }
            6 => {
                cfg.can_move_backward = !cfg.can_move_backward;
            }
            7 => {
                map.reset_game_data(player, map_resource, event);
                menu_manager.set_view_id(GameState::MainMenu);
            }
            _ => {}
        };
    }

    pub fn escape(
        &mut self,
        map: &mut Map,
        map_resource: &mut MapResource,
        player: &mut Player,
        menu_manager: &mut MenuManager,
        event: &mut Event,
    ) {
        if self.in_set_key {
            self.reset_set_key = true;
            return;
        }

        if self.escape_to_main_menu {
            map.reset_game_data(player, map_resource, event);
            menu_manager.set_view_id(GameState::MainMenu);
        } else {
            menu_manager.set_view_id(GameState::Pause);
        }
    }

    pub fn set_key(&mut self, key_id: i32, cfg: &mut CFG) {
        if self.in_set_key
            && key_id != (SDL_KeyCode::SDLK_KP_ENTER as i32)
            && key_id != (SDL_KeyCode::SDLK_RETURN as i32)
            && key_id != (SDL_KeyCode::SDLK_ESCAPE as i32)
        {
            match self.menu.active_menu_option {
                1 => {
                    cfg.key_id_a = key_id;
                    if cfg.key_id_d == key_id {
                        cfg.key_id_d = 0;
                    }
                    if cfg.key_id_s == key_id {
                        cfg.key_id_s = 0;
                    }
                    if cfg.key_id_space == key_id {
                        cfg.key_id_space = 0;
                    }
                    if cfg.key_id_shift == key_id {
                        cfg.key_id_shift = 0;
                    }
                }
                2 => {
                    cfg.key_id_s = key_id;
                    if cfg.key_id_d == key_id {
                        cfg.key_id_d = 0;
                    }
                    if cfg.key_id_a == key_id {
                        cfg.key_id_a = 0;
                    }
                    if cfg.key_id_space == key_id {
                        cfg.key_id_space = 0;
                    }
                    if cfg.key_id_shift == key_id {
                        cfg.key_id_shift = 0;
                    }
                }
                3 => {
                    cfg.key_id_d = key_id;
                    if cfg.key_id_s == key_id {
                        cfg.key_id_s = 0;
                    }
                    if cfg.key_id_a == key_id {
                        cfg.key_id_a = 0;
                    }
                    if cfg.key_id_space == key_id {
                        cfg.key_id_space = 0;
                    }
                    if cfg.key_id_shift == key_id {
                        cfg.key_id_shift = 0;
                    }
                }
                4 => {
                    cfg.key_id_space = key_id;
                    if cfg.key_id_d == key_id {
                        cfg.key_id_d = 0;
                    }
                    if cfg.key_id_a == key_id {
                        cfg.key_id_a = 0;
                    }
                    if cfg.key_id_s == key_id {
                        cfg.key_id_s = 0;
                    }
                    if cfg.key_id_shift == key_id {
                        cfg.key_id_shift = 0;
                    }
                }
                5 => {
                    cfg.key_id_shift = key_id;
                    if cfg.key_id_d == key_id {
                        cfg.key_id_d = 0;
                    }
                    if cfg.key_id_a == key_id {
                        cfg.key_id_a = 0;
                    }
                    if cfg.key_id_space == key_id {
                        cfg.key_id_space = 0;
                    }
                    if cfg.key_id_s == key_id {
                        cfg.key_id_s = 0;
                    }
                }
                _ => {}
            };
            self.reset_set_key = true;
        } else if key_id == (SDL_KeyCode::SDLK_ESCAPE as i32) {
            self.reset_set_key = true;
        }
    }

    pub fn set_active_menu_option(&mut self, val: i32) {
        self.menu.active_menu_option = val;
    }
}

impl LikeMenu for OptionsMenu {
    fn draw(
        &mut self,
        text: &mut crate::text::Text,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        _menu_manager: &mut super::MenuManager,
        _smb_logo: &mut crate::cimg::CIMG,
        map: &mut crate::map::Map,
        cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        canvas.set_blend_mode(BlendMode::BLEND);
        canvas.set_draw_color((4, 4, 4, 235));
        let _ = canvas.fill_rect(self.r_rect);
        canvas.set_draw_color((255, 255, 255, 255));

        let rect: Rect = (
            self.r_rect.x + 1,
            self.r_rect.y + 1,
            (self.r_rect.w - 2) as u32,
            (self.r_rect.h - 2) as u32,
        )
            .into();
        let _ = canvas.draw_rect(rect);

        for (i, option) in self.menu.menu_options.iter().enumerate() {
            let rgb = if (i as i32) == self.menu.active_menu_option {
                (255, 255, 255)
            } else {
                (90, 90, 90)
            };
            text.draw_with_rgb(
                canvas,
                option.text.clone(),
                option.xy.0,
                option.xy.1,
                16,
                rgb,
            );
        }

        canvas.set_draw_color((4, 4, 4, 245));
        let _ = canvas.fill_rect(self.r_volumn_bg);

        let rgb = if self.menu.active_menu_option == 0 {
            (150, 150, 150, 255)
        } else {
            (90, 90, 90, 255)
        };
        canvas.set_draw_color(rgb);
        let _ = canvas.fill_rect(self.r_volumn);

        if self.menu.active_menu_option == 0 {
            canvas.set_draw_color((255, 255, 255, 255));
            let _ = canvas.draw_rect(self.r_volumn_bg);
        } else {
            canvas.set_draw_color((160, 160, 160, 55));
            let _ = canvas.draw_rect(self.r_volumn);
        }

        text.draw_with_rgb(
            canvas,
            "A",
            185,
            89,
            16,
            if self.menu.active_menu_option == 1 {
                (255, 255, 255)
            } else {
                (90, 90, 90)
            },
        );

        text.draw_with_rgb(
            canvas,
            "S",
            185,
            113,
            16,
            if self.menu.active_menu_option == 2 {
                (255, 255, 255)
            } else {
                (90, 90, 90)
            },
        );

        text.draw_with_rgb(
            canvas,
            "D",
            185,
            137,
            16,
            if self.menu.active_menu_option == 3 {
                (255, 255, 255)
            } else {
                (90, 90, 90)
            },
        );

        text.draw_with_rgb(
            canvas,
            "SPACE",
            185,
            161,
            16,
            if self.menu.active_menu_option == 4 {
                (255, 255, 255)
            } else {
                (90, 90, 90)
            },
        );

        text.draw_with_rgb(
            canvas,
            "LSHIFT",
            185,
            185,
            16,
            if self.menu.active_menu_option == 5 {
                (255, 255, 255)
            } else {
                (90, 90, 90)
            },
        );

        text.draw_with_rgb(
            canvas,
            if cfg.can_move_backward {
                "TRUE"
            } else {
                "FALSE"
            },
            357,
            209,
            16,
            if self.menu.active_menu_option == 6 {
                (255, 255, 255)
            } else {
                (90, 90, 90)
            },
        );

        if self.in_set_key {
            canvas.set_draw_color((20, 20, 20, 245));
            let _ = canvas.fill_rect(self.r_set_key_rect);
            canvas.set_draw_color((255, 255, 255, 255));

            let rect: Rect = (
                self.r_set_key_rect.x + 1,
                self.r_set_key_rect.y + 1,
                (self.r_set_key_rect.w - 2) as u32,
                (self.r_set_key_rect.h - 2) as u32,
            )
                .into();
            let _ = canvas.draw_rect(rect);

            let it = &self.menu.menu_options[self.menu.active_menu_option as usize];
            text.draw_with_rgb(
                canvas,
                format!("PRESS KEY FOR {}", it.text.clone()),
                92,
                self.r_set_key_rect.y + 16,
                16,
                (255, 255, 255),
            );
            text.draw_with_rgb(
                canvas,
                "PRESS ESC TO CANCEL",
                92,
                self.r_set_key_rect.y + 40,
                16,
                (255, 255, 255),
            );
        }

        canvas.set_blend_mode(BlendMode::NONE);
        map.set_background_color(canvas);
    }

    fn update(
        &mut self,
        _map: &mut crate::map::Map,
        _music_manager: &mut crate::music_manager::MusicManager,
        _time_system: &sdl2::TimerSubsystem,
        _smb_logo: &mut crate::cimg::CIMG,
        _player: &mut Player,
        _map_resource: &mut MapResource,
    ) {
        if self.reset_set_key {
            self.in_set_key = false;
            self.reset_set_key = false;
        }
    }

    fn update_active_button(
        &mut self,
        direction: i32,
        music_manager: &mut crate::music_manager::MusicManager,
        time_system: &sdl2::TimerSubsystem,
        map: &mut crate::map::Map,
    ) {
        if self.menu.active_menu_option == 0 && (direction == 1 || direction == 3) {
            match direction {
                1 => {
                    let val = if music_manager.volume < 100 {
                        music_manager.volume + 5
                    } else {
                        100
                    };
                    music_manager.set_volume(val);
                }
                3 => {
                    let val = if music_manager.volume > 0 {
                        music_manager.volume - 5
                    } else {
                        0
                    };
                    music_manager.set_volume(val);
                }
                _ => {}
            }
            self.update_volume_rect(music_manager);
            music_manager.play_chunk(ChunkState::COIN);
        }

        if !self.in_set_key {
            self.menu
                .update_active_button(direction, music_manager, time_system, map);
        }
    }
}
