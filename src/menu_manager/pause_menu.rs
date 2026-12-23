use sdl2::{rect::Rect, render::BlendMode};

use crate::{
    cfg::CFG,
    enums::GameState,
    event::Event,
    map::{Map, MapResource},
    menu_manager::{LikeMenu, MainMenu, Menu, MenuManager, MenuOption, options_menu::OptionsMenu},
    music_manager::MusicManager,
    player::Player,
};

pub struct PauseMenu {
    menu: Menu,
    r_pause: Rect,
}

impl PauseMenu {
    pub fn new() -> Self {
        let mut menu = Menu::default();
        menu.menu_options.push(MenuOption::from("RESUME", 0, 156));
        menu.menu_options.push(MenuOption::from("OPTIONS", 0, 180));
        menu.menu_options
            .push(MenuOption::from("QUIT TO MENU", 0, 228));
        menu.menu_options
            .push(MenuOption::from("QUIT TO DESKTOP", 0, 252));
        menu.num_of_menu_options = menu.menu_options.len() as i32;

        Self {
            menu,
            r_pause: (220i32, 140i32, 360u32, 142u32).into(),
        }
    }

    pub fn enter(
        &mut self,
        menu_manager: &mut MenuManager,
        options_menu: &mut OptionsMenu,
        main_menu: &mut MainMenu,
        music_manager: &mut MusicManager,
        map: &mut Map,
        map_resource: &mut MapResource,
        player: &mut Player,
        cfg: &mut CFG,
        event: &mut Event,
    ) {
        match self.menu.active_menu_option {
            0 => {
                menu_manager.set_view_id(GameState::Game);
                music_manager.play_music();
            }
            1 => {
                options_menu.set_escape_to_main_menu(false);
                MenuManager::reset_active_option_id(
                    GameState::Options,
                    main_menu,
                    options_menu,
                    self,
                );

                options_menu.update_volume_rect(music_manager);
                menu_manager.set_view_id(GameState::Options);
            }
            2 => {
                map.reset_game_data(player, map_resource, event);
                menu_manager.set_view_id(GameState::MainMenu);
            }
            3 => {
                cfg.quit_game = true;
            }
            _ => {}
        };
    }

    pub fn escape(&mut self, menu_manager: &mut MenuManager, music_manager: &mut MusicManager) {
        menu_manager.set_view_id(GameState::Game);
        music_manager.pause_music();
    }

    pub fn set_active_menu_option(&mut self, val: i32) {
        self.menu.active_menu_option = val;
    }
}

impl LikeMenu for PauseMenu {
    fn draw(
        &mut self,
        text: &mut crate::text::Text,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        _menu_manager: &mut super::MenuManager,
        _smb_logo: &mut crate::cimg::CIMG,
        map: &mut crate::map::Map,
        _cfg: &mut crate::cfg::CFG,
        _map_resource: &mut MapResource,
    ) {
        canvas.set_blend_mode(BlendMode::BLEND);
        canvas.set_draw_color((4, 4, 4, 235));
        let _ = canvas.fill_rect(self.r_pause);
        canvas.set_draw_color((255, 255, 255, 255));

        let rect: Rect = (
            self.r_pause.x + 1,
            self.r_pause.y + 1,
            (self.r_pause.w - 2) as u32,
            (self.r_pause.h - 2) as u32,
        )
            .into();
        let _ = canvas.draw_rect(rect);

        for (i, option) in self.menu.menu_options.iter().enumerate() {
            let rgb = if (i as i32) == self.menu.active_menu_option {
                (255, 255, 255)
            } else {
                (90, 90, 90)
            };
            text.draw_center_x(canvas, option.text.clone(), option.xy.1, 16, rgb);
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
        _player: &mut crate::player::Player,
        _map_resource: &mut MapResource,
    ) {
    }

    fn update_active_button(
        &mut self,
        direction: i32,
        music_manager: &mut crate::music_manager::MusicManager,
        time_system: &sdl2::TimerSubsystem,
        map: &mut crate::map::Map,
    ) {
        self.menu
            .update_active_button(direction, music_manager, time_system, map);
    }
}
