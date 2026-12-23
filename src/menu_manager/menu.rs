use sdl2::{TimerSubsystem, render::Canvas, video::Window};

use crate::{
    cfg::CFG,
    cimg::CIMG,
    map::{Map, MapResource},
    menu_manager::{MenuManager, MenuOption},
    music_manager::MusicManager,
    player::Player,
    text::Text,
};

pub(super) trait LikeMenu {
    fn update(
        &mut self,
        map: &mut Map,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
        smb_logo: &mut CIMG,
        player: &mut Player,
        map_resource: &mut MapResource,
    );
    fn draw(
        &mut self,
        text: &mut Text,
        canvas: &mut Canvas<Window>,
        menu_manager: &mut MenuManager,
        smb_logo: &mut CIMG,
        map: &mut Map,
        cfg: &mut CFG,
        map_resource: &mut MapResource,
    );
    fn update_active_button(
        &mut self,
        direction: i32,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
        map: &mut Map,
    );
}

pub struct Menu {
    pub menu_options: Vec<MenuOption>,
    pub active_menu_option: i32,
    pub num_of_menu_options: i32,
}

impl Default for Menu {
    fn default() -> Self {
        Menu {
            menu_options: Vec::new(),
            active_menu_option: 0,
            num_of_menu_options: 0,
        }
    }
}

impl LikeMenu for Menu {
    fn update(
        &mut self,
        _map: &mut Map,
        _music_manager: &mut MusicManager,
        _time_system: &TimerSubsystem,
        _smb_logo: &mut CIMG,
        _player: &mut Player,
        _map_resource: &mut MapResource,
    ) {
    }

    fn draw(
        &mut self,
        text: &mut Text,
        canvas: &mut Canvas<Window>,
        menu_manager: &mut MenuManager,
        _smb_logo: &mut CIMG,
        _map: &mut Map,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        for menu_option in self.menu_options.iter() {
            text.draw_with_default_font_size(
                canvas,
                menu_option.text.clone(),
                menu_option.xy.0,
                menu_option.xy.1,
            );
        }
        let active_option = &self.menu_options[self.active_menu_option as usize];
        menu_manager.active_menu_option.draw_with_offset(
            canvas,
            active_option.xy.0 - 32,
            active_option.xy.1,
        );
    }

    fn update_active_button(
        &mut self,
        direction: i32,
        _music_manager: &mut MusicManager,
        _time_system: &TimerSubsystem,
        _map: &mut Map,
    ) {
        match direction {
            // 往上
            0 => {
                if self.active_menu_option - 1 < 0 {
                    self.active_menu_option = self.num_of_menu_options - 1
                } else {
                    self.active_menu_option -= 1;
                }
            }
            // 往下
            2 => {
                if self.active_menu_option >= self.num_of_menu_options - 1 {
                    self.active_menu_option = 0;
                } else {
                    self.active_menu_option += 1;
                }
            }
            _ => {}
        }
    }
}
