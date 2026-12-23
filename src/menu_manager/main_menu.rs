use sdl2::{TimerSubsystem, rect::Rect, render::BlendMode};

use crate::{
    cfg::{CFG, GAME_HEIGHT},
    cimg::CIMG,
    enums::{GameState, LoadingState, MusicState},
    event::Event,
    map::{Map, MapResource},
    menu_manager::{
        Menu, MenuManager, MenuOption, about_menu::AboutMenu, loading_menu::LoadingMenu,
        menu::LikeMenu, options_menu::OptionsMenu, pause_menu::PauseMenu,
    },
    music_manager::MusicManager,
    player::Player,
};

pub struct MainMenu {
    menu: Menu,

    select_world: bool,
    active_world_id: i32,
    active_second_world_id: i32,
    r_select_world: Rect,
}

impl MainMenu {
    pub fn new() -> Self {
        let mut menu = Menu::default();
        menu.menu_options
            .push(MenuOption::from("1 PLAYER GAME", 178, 276));
        menu.menu_options
            .push(MenuOption::from("OPTIONS", 222, 308));
        menu.menu_options.push(MenuOption::from("ABOUT", 237, 340));
        menu.num_of_menu_options = menu.menu_options.len() as i32;

        MainMenu {
            menu,
            select_world: false,
            r_select_world: (122i32, 280i32, 306u32, 72u32).into(),
            active_world_id: 0,
            active_second_world_id: 0,
        }
    }

    pub fn enter(
        &mut self,
        menu_manager: &mut MenuManager,
        time_system: &TimerSubsystem,
        map: &mut Map,
        player: &mut Player,
        music_manager: &mut MusicManager,
        map_resource: &mut MapResource,
        loading_menu: &mut LoadingMenu,
        about_menu: &mut AboutMenu,
        options_menu: &mut OptionsMenu,
        pause_menu: &mut PauseMenu,
        event: &mut Event,
    ) {
        match self.menu.active_menu_option {
            0 => {
                if self.select_world {
                    loading_menu.update_time(time_system);
                    map.reset_game_data(player, map_resource, event);
                    map.set_current_level_id(
                        self.active_world_id * 4 + self.active_second_world_id,
                        map_resource,
                        event,
                    );
                    menu_manager.set_view_id(GameState::GameLoading);

                    loading_menu.set_loading_state(LoadingState::Loading);
                    map.set_spawn_point_id(0);
                    self.select_world = false;
                } else {
                    self.select_world = true;
                }
            }
            1 => {
                MenuManager::reset_active_option_id(
                    GameState::Options,
                    self,
                    options_menu,
                    pause_menu,
                );
                menu_manager.set_view_id(GameState::Options);
            }
            2 => {
                about_menu.update_time(time_system);
                menu_manager.set_view_id(GameState::About);
                music_manager.play_the_music(MusicState::OVERWORLD);
            }
            _ => {}
        };
    }

    pub fn escape(&mut self) {
        self.select_world = false;
    }

    pub fn set_active_menu_option(&mut self, val: i32) {
        self.menu.active_menu_option = val;
    }
}

impl LikeMenu for MainMenu {
    fn draw(
        &mut self,
        text: &mut crate::text::Text,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        menu_manager: &mut MenuManager,
        smb_logo: &mut CIMG,
        map: &mut Map,
        cfg: &mut CFG,
        map_resource: &mut MapResource,
    ) {
        smb_logo.draw_with_offset(canvas, 80, 48);
        // 绘制菜单项
        // 1 PLAYER GAME
        //    OPTIONS
        //     ABOUT
        self.menu
            .draw(text, canvas, menu_manager, smb_logo, map, cfg, map_resource);

        // 绘制左下角的文字
        // 绘制文字的阴影
        text.draw_with_rgb(
            canvas,
            "WWW.LUKASZJAKOWSKI.PL",
            4,
            GAME_HEIGHT as i32 - 4 - 8,
            8,
            (0, 0, 0),
        );
        // 绘制文字
        text.draw_with_rgb(
            canvas,
            "WWW.LUKASZJAKOWSKI.PL",
            5,
            GAME_HEIGHT as i32 - 5 - 8,
            8,
            (255, 255, 255),
        );

        if !self.select_world {
            return;
        }

        canvas.set_blend_mode(BlendMode::BLEND);
        canvas.set_draw_color((4u8, 4u8, 4u8, 235u8));
        let _ = canvas.fill_rect(self.r_select_world);
        canvas.set_draw_color((255u8, 255u8, 255u8, 255u8));

        let r_select_world: Rect = (
            self.r_select_world.x + 1,
            self.r_select_world.y + 1,
            (self.r_select_world.w - 2) as u32,
            (self.r_select_world.h - 2) as u32,
        )
            .into();
        let _ = canvas.draw_rect(r_select_world);

        let s = "SELECT WORLD".to_string();
        let text_width = text.get_text_width_by_default_font_size(s.clone());
        let x = self.r_select_world.x + self.r_select_world.w / 2 - text_width / 2;
        let y = self.r_select_world.y + 16;
        text.draw_with_rgb(canvas, s, x, y, 16, (255, 255, 255));

        let mut extra_x = 0;
        for i in 0..8 {
            // 绘制高亮的关卡号
            if i == self.active_world_id {
                text.draw_with_rgb(
                    canvas,
                    format!("{}-{}", i + 1, self.active_second_world_id + 1),
                    self.r_select_world.x + 16 * (i + 1) + 16 * i + extra_x,
                    self.r_select_world.y + 16 + 24,
                    16,
                    (255, 255, 255),
                );
                extra_x = 32;
                continue;
            }

            // 绘制默认的关卡号
            text.draw_with_rgb(
                canvas,
                format!("{}", i + 1),
                self.r_select_world.x + 16 * (i + 1) + 16 * i + extra_x,
                self.r_select_world.y + 16 + 24,
                16,
                (90, 90, 90),
            );
        }

        canvas.set_blend_mode(BlendMode::NONE);
        map.set_background_color(canvas);
    }

    fn update(
        &mut self,
        map: &mut Map,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
        smb_logo: &mut CIMG,
        player: &mut Player,
        map_resource: &mut MapResource,
    ) {
        music_manager.stop_music();
        self.menu.update(
            map,
            music_manager,
            time_system,
            smb_logo,
            player,
            map_resource,
        );
    }

    fn update_active_button(
        &mut self,
        direction: i32,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
        map: &mut Map,
    ) {
        match direction {
            // 往上
            0 => {
                if !self.select_world {
                    self.menu
                        .update_active_button(direction, music_manager, time_system, map);
                } else {
                    if self.active_second_world_id < 1 {
                        self.active_second_world_id = 3;
                    } else {
                        self.active_second_world_id -= 1;
                    }
                }
            }
            // 往下
            1 => {
                if self.select_world {
                    if self.active_world_id < 7 {
                        self.active_world_id += 1;
                    } else {
                        self.active_world_id = 0;
                    }
                }
            }
            2 => {
                if !self.select_world {
                    self.menu
                        .update_active_button(direction, music_manager, time_system, map);
                } else {
                    if self.active_second_world_id > 2 {
                        self.active_second_world_id = 0;
                    } else {
                        self.active_second_world_id += 1;
                    }
                }
            }
            3 => {
                if self.select_world {
                    if self.active_world_id > 0 {
                        self.active_world_id -= 1;
                    } else {
                        self.active_world_id = 7;
                    }
                }
            }
            _ => {}
        };
    }
}
