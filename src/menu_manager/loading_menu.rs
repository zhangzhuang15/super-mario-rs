use sdl2::{TimerSubsystem, render::Canvas, video::Window};

use crate::{
    enums::{GameState, LoadingState},
    event::Event,
    map::{Map, MapResource},
    menu_manager::{Menu, MenuManager},
    music_manager::MusicManager,
    player::Player,
    text::Text,
};

pub struct LoadingMenu {
    menu: Menu,
    time: u32,
    loading_state: LoadingState,
}

impl LoadingMenu {
    pub fn new() -> Self {
        LoadingMenu {
            menu: Menu::default(),
            time: 0,
            loading_state: LoadingState::Loading,
        }
    }

    pub fn from(menu: Menu) -> Self {
        LoadingMenu {
            menu,
            time: 0,
            loading_state: LoadingState::Loading,
        }
    }

    pub fn update(
        &mut self,
        map: &mut Map,
        time_system: &TimerSubsystem,
        menu_manager: &mut MenuManager,
        music_manager: &mut MusicManager,
        player: &mut Player,
        map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        let now = time_system.ticks();
        let offset = match self.loading_state {
            LoadingState::Loading => 0,
            _ => 2750,
        };
        if now >= self.time + 2500 + offset {
            match self.loading_state {
                LoadingState::Loading => {
                    if !map.in_event {
                        map.set_spawn_point(player);
                        map.load_lvl(map_resource, event);
                    }

                    menu_manager.set_view_id(GameState::Game);
                    music_manager.change_music(map, event, true, true);
                }
                _ => {
                    map.reset_game_data(player, map_resource, event);
                    menu_manager.set_view_id(GameState::MainMenu);
                }
            }
        } else {
            music_manager.stop_music();
        }

        map.update_blocks(time_system);
    }

    pub fn draw(
        &mut self,
        canvas: &mut Canvas<Window>,
        map: &mut Map,
        text: &mut Text,
        menu_manager: &mut MenuManager,
        player: &mut Player,
    ) {
        match self.loading_state {
            LoadingState::Loading => {
                // 绘制选中关卡后进入到的界面
                map.draw_game_layout(canvas, text, menu_manager, player);
                // 绘制中间的 WORLD
                text.draw_with_default_font_size(canvas, "WORLD", 320, 144);
                // 绘制中间的 WORLD 关卡号
                text.draw_with_default_font_size(canvas, map.level_name(), 416, 144);
                // 绘制马里奥图像
                let hit_box_y = player.hit_box_y();
                player
                    .borrow_sprite_mut()
                    .get_current_texture()
                    .draw_with_offset(canvas, 342, 210 - hit_box_y / 2);

                // 绘制 x 号；
                // 这里虽然用‘y’, 但意思不是把 y 画出来，只是取'y'作为编码
                // 值，当作索引号使用，该索引取出来的结果是'x'
                text.draw_with_default_font_size(canvas, "y", 384, 208);

                if player.life > 9 {
                    // 绘制👑
                    map.get_block_mut(180).draw(canvas, 410, 210);
                }

                // 绘制还有多少命
                text.draw_with_default_font_size(canvas, format!("{}", player.life), 432, 208);
                text.draw_center_x_with_default_config(
                    canvas,
                    "REMEMBER THAT YOU CAN RUN WITH LSHIFT",
                    400,
                );
            }
            LoadingState::GameOver => {
                map.draw_game_layout(canvas, text, menu_manager, player);
                text.draw_center_x_with_default_config(canvas, "GAME OVER", 240);
            }
        }
    }

    pub fn update_time(&mut self, time_system: &TimerSubsystem) {
        self.time = time_system.ticks();
    }

    pub fn set_loading_state(&mut self, state: LoadingState) {
        self.loading_state = state;
    }

    pub fn set_active_menu_option(&mut self, val: i32) {
        self.menu.active_menu_option = val;
    }
}
