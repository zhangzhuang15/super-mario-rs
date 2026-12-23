mod about_menu;
mod loading_menu;
mod main_menu;
mod menu;
mod menu_option;
mod options_menu;
mod pause_menu;

use crate::{
    cfg::CFG,
    cimg::CIMG,
    enums::GameState,
    event::Event,
    map::{Map, MapResource},
    menu_manager::menu::LikeMenu,
    music_manager::MusicManager,
    player::Player,
    text::Text,
};
use about_menu::AboutMenu;
use loading_menu::LoadingMenu;
use main_menu::MainMenu;
use menu::Menu;
use options_menu::OptionsMenu;
use pause_menu::PauseMenu;

use menu_option::MenuOption;
use sdl2::{
    TimerSubsystem,
    render::{Canvas, TextureCreator},
    video::{Window, WindowContext},
};

pub struct MenuCompositor {
    pub main_menu: MainMenu,
    pub loading_menu: LoadingMenu,
    pub about_menu: AboutMenu,
    pub options_menu: OptionsMenu,
    pub pause_menu: PauseMenu,
}

impl MenuCompositor {
    pub fn new() -> Self {
        Self {
            main_menu: MainMenu::new(),
            loading_menu: LoadingMenu::new(),
            options_menu: OptionsMenu::new(),
            about_menu: AboutMenu::new(),
            pause_menu: PauseMenu::new(),
        }
    }
}

pub struct MenuManager<'a> {
    pub active_menu_option: CIMG<'a>,
    pub current_game_state: GameState,
}

impl<'a> MenuManager<'a> {
    pub fn from(creator: &'a TextureCreator<WindowContext>) -> Self {
        MenuManager {
            active_menu_option: CIMG::from("active_option".to_string(), creator),
            current_game_state: GameState::MainMenu,
        }
    }

    pub fn set_background_color(
        &self,
        canvas: &mut Canvas<Window>,
        map: &mut Map,
        menu_compositor: &mut MenuCompositor,
    ) {
        match self.current_game_state {
            GameState::GameLoading => {
                canvas.set_draw_color((0, 0, 0, 255));
            }
            GameState::Game => {
                map.set_background_color(canvas);
            }
            GameState::MainMenu => {
                map.set_background_color(canvas);
            }
            GameState::About => {
                menu_compositor.about_menu.set_background_color(canvas);
            }
            _ => {}
        }
    }

    pub fn set_view_id(&mut self, view_id: GameState) {
        self.current_game_state = view_id;
    }

    #[inline]
    pub fn reset_active_option_id(
        game_state: GameState,
        main_menu: &mut MainMenu,
        options_menu: &mut OptionsMenu,
        pause_menu: &mut PauseMenu,
    ) {
        match game_state {
            GameState::MainMenu => {
                main_menu.set_active_menu_option(0);
            }
            GameState::Options => {
                options_menu.set_active_menu_option(0);
            }
            GameState::Pause => {
                pause_menu.set_active_menu_option(0);
            }
            _ => {}
        };
    }

    pub fn update(
        &mut self,
        map: &mut Map,
        smb_logo: &mut CIMG,
        menu_compositor: &mut MenuCompositor,
        music_manager: &mut MusicManager,
        map_resource: &mut MapResource,
        time_system: &TimerSubsystem,
        player: &mut Player,
        cfg: &mut CFG,
        event: &mut Event,
    ) {
        match self.current_game_state {
            GameState::MainMenu => {
                menu_compositor.main_menu.update(
                    map,
                    music_manager,
                    time_system,
                    smb_logo,
                    player,
                    map_resource,
                );
                map.update_blocks(time_system);
            }
            GameState::GameLoading => {
                menu_compositor.loading_menu.update(
                    map,
                    time_system,
                    self,
                    music_manager,
                    player,
                    map_resource,
                    event,
                );
            }
            GameState::Game => {
                map.update(
                    time_system,
                    map_resource,
                    event,
                    music_manager,
                    player,
                    cfg,
                    self,
                    menu_compositor,
                );
                map.update_minions_collisions(
                    time_system,
                    map_resource,
                    music_manager,
                    player,
                    cfg,
                    event,
                );
            }
            GameState::About => {
                map.update_minions(time_system, map_resource, music_manager, player, cfg);
                map.update_minion_blocks(time_system);
                map.update_blocks(time_system);
                menu_compositor.about_menu.update(
                    map,
                    music_manager,
                    time_system,
                    smb_logo,
                    player,
                    map_resource,
                );
            }
            GameState::Options => {
                menu_compositor.options_menu.update(
                    map,
                    music_manager,
                    time_system,
                    smb_logo,
                    player,
                    map_resource,
                );
            }
            GameState::Pause => {
                menu_compositor.pause_menu.update(
                    map,
                    music_manager,
                    time_system,
                    smb_logo,
                    player,
                    map_resource,
                );
            }
        };
    }

    pub fn draw(
        &mut self,
        canvas: &mut Canvas<Window>,
        map: &mut Map,
        player: &mut Player,
        smb_logo: &mut CIMG,
        menu_compositor: &mut MenuCompositor,
        music_manager: &mut MusicManager,
        text: &mut Text,
        cfg: &mut CFG,
        map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        match self.current_game_state {
            // 刚打开游戏后，进入的主页面
            GameState::MainMenu => {
                map.draw_map(canvas, map_resource, text);
                player.draw(canvas, map, self, music_manager, event);
                map.draw_game_layout(canvas, text, self, player);
                menu_compositor.main_menu.draw(
                    text,
                    canvas,
                    self,
                    smb_logo,
                    map,
                    cfg,
                    map_resource,
                );
            }
            // 选中 1 player 之后，进入到的页面
            GameState::GameLoading => {
                menu_compositor
                    .loading_menu
                    .draw(canvas, map, text, self, player);
            }
            // 玩游戏时的页面
            GameState::Game => {
                map.draw(
                    canvas,
                    text,
                    self,
                    player,
                    map_resource,
                    music_manager,
                    event,
                );
            }
            GameState::About => {
                map.draw_map(canvas, map_resource, text);
                map.draw_minions(canvas, map_resource, music_manager);
                menu_compositor.about_menu.draw(
                    text,
                    canvas,
                    self,
                    smb_logo,
                    map,
                    cfg,
                    map_resource,
                );
            }
            // 点击“options”，进入大的页面
            GameState::Options => {
                map.draw_map(canvas, map_resource, text);
                map.draw_minions(canvas, map_resource, music_manager);
                player.draw(canvas, map, self, music_manager, event);
                map.draw_game_layout(canvas, text, self, player);
            }
            GameState::Pause => {
                map.draw_map(canvas, map_resource, text);
                map.draw_minions(canvas, map_resource, music_manager);
                player.draw(canvas, map, self, music_manager, event);
                map.draw_game_layout(canvas, text, self, player);
                menu_compositor.pause_menu.draw(
                    text,
                    canvas,
                    self,
                    smb_logo,
                    map,
                    cfg,
                    map_resource,
                );
            }
        };
    }

    pub fn key_pressed(
        &mut self,
        direction: i32,
        menu_compositor: &mut MenuCompositor,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
        map: &mut Map,
    ) {
        match self.current_game_state {
            GameState::MainMenu => {
                menu_compositor.main_menu.update_active_button(
                    direction,
                    music_manager,
                    time_system,
                    map,
                );
            }
            GameState::Options => {
                menu_compositor.options_menu.update_active_button(
                    direction,
                    music_manager,
                    time_system,
                    map,
                );
            }
            GameState::Pause => {
                menu_compositor.pause_menu.update_active_button(
                    direction,
                    music_manager,
                    time_system,
                    map,
                );
            }
            _ => {}
        }
    }

    pub fn enter(
        &mut self,
        menu_compositor: &mut MenuCompositor,
        map: &mut Map,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
        player: &mut Player,
        cfg: &mut CFG,
        event: &mut Event,
    ) {
        match self.current_game_state {
            GameState::MainMenu => {
                menu_compositor.main_menu.enter(
                    self,
                    time_system,
                    map,
                    player,
                    music_manager,
                    map_resource,
                    &mut menu_compositor.loading_menu,
                    &mut menu_compositor.about_menu,
                    &mut menu_compositor.options_menu,
                    &mut menu_compositor.pause_menu,
                    event,
                );
            }
            GameState::Game => {
                map.set_draw_lines(!map.draw_lines);
            }
            GameState::About => {
                AboutMenu::enter(
                    map,
                    music_manager,
                    self,
                    map_resource,
                    &mut menu_compositor.main_menu,
                    &mut menu_compositor.options_menu,
                    &mut menu_compositor.pause_menu,
                    event,
                );
            }
            GameState::Options => {
                menu_compositor.options_menu.enter(
                    music_manager,
                    cfg,
                    map,
                    map_resource,
                    player,
                    self,
                    event,
                );
            }
            GameState::Pause => {
                menu_compositor.pause_menu.enter(
                    self,
                    &mut menu_compositor.options_menu,
                    &mut menu_compositor.main_menu,
                    music_manager,
                    map,
                    map_resource,
                    player,
                    cfg,
                    event,
                );
            }
            GameState::GameLoading => {}
        };
    }

    pub fn escape(
        &mut self,
        menu_compositor: &mut MenuCompositor,
        music_manager: &mut MusicManager,
        map: &mut Map,
        map_resource: &mut MapResource,
        player: &mut Player,
        event: &mut Event,
    ) {
        match self.current_game_state {
            GameState::MainMenu => {
                menu_compositor.main_menu.escape();
            }
            GameState::Pause => {
                menu_compositor.pause_menu.escape(self, music_manager);
            }
            GameState::Options => {
                menu_compositor
                    .options_menu
                    .escape(map, map_resource, player, self, event);
            }
            GameState::About => {
                AboutMenu::enter(
                    map,
                    music_manager,
                    self,
                    map_resource,
                    &mut menu_compositor.main_menu,
                    &mut menu_compositor.options_menu,
                    &mut menu_compositor.pause_menu,
                    event,
                );
            }
            GameState::Game => {}
            GameState::GameLoading => {}
        };
    }

    pub fn set_key(&mut self, key_id: i32, menu_compositor: &mut MenuCompositor, cfg: &mut CFG) {
        match self.current_game_state {
            GameState::Options => {
                menu_compositor.options_menu.set_key(key_id, cfg);
            }
            _ => {}
        };
    }
}
