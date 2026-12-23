use sdl2::{
    TimerSubsystem,
    libc::{rand, srand, time},
    render::Canvas,
    video::Window,
};

use crate::{
    cfg::{CFG, GAME_HEIGHT, GAME_WIDTH},
    enums::{Direction, GameState},
    event::Event,
    map::{Map, MapResource},
    menu_manager::{
        MainMenu, Menu, MenuManager, MenuOption, menu::LikeMenu, options_menu::OptionsMenu,
        pause_menu::PauseMenu,
    },
    music_manager::MusicManager,
    player::Player,
};

pub struct AboutMenu {
    menu: Menu,
    time: u32,
    c_rgb: (i32, i32, i32),
    n_rgb: (i32, i32, i32),
    color_step_id: i32,
    color_id: i32,
    /// 只能是 left or right
    /// cpp版本源码中，true对应Right
    move_direction: Direction,
    num_of_units: i32,
}

impl AboutMenu {
    pub fn new() -> Self {
        unsafe {
            srand(time(std::ptr::null_mut()) as u32);
        };

        let mut menu = Menu::default();
        menu.menu_options
            .push(MenuOption::from("MAIN MENU", 150, 340));
        menu.num_of_menu_options = menu.menu_options.len() as i32;

        Self {
            menu,
            time: 0,
            c_rgb: (93, 148, 252),
            n_rgb: (0, 0, 0),
            color_step_id: 1,
            color_id: 0,
            move_direction: Direction::Right,
            num_of_units: 0,
        }
    }

    pub fn update_time(&mut self, time_system: &TimerSubsystem) {
        self.time = time_system.ticks();
    }

    pub fn set_background_color(&self, canvas: &mut Canvas<Window>) {
        let val = self.c_rgb.clone();
        let val = (val.0 as u8, val.1 as u8, val.2 as u8, 255u8);
        canvas.set_draw_color(val);
    }

    pub fn get_color_step(&self, old: i32, new: i32) -> i32 {
        old + (old - new).abs() * (self.color_step_id / 30)
    }

    pub fn next_color(&mut self) {
        let n = self.color_id;

        while n == self.color_id {
            let rand_value = unsafe { rand() };
            self.color_id = rand_value % 16;
        }

        self.color_id += 1;

        self.n_rgb = match self.color_id {
            0 => (73, 133, 203),
            1 => (197, 197, 223),
            2 => (27, 60, 173),
            3 => (6, 21, 86),
            4 => (183, 85, 76),
            5 => (110, 58, 70),
            6 => (55, 19, 63),
            7 => (115, 53, 126),
            8 => (227, 200, 0),
            9 => (255, 180, 2),
            10 => (231, 51, 24),
            11 => (255, 180, 2),
            12 => (4, 2, 15),
            13 => (135, 178, 168),
            14 => (64, 43, 24),
            15 => {
                let rand_value1 = unsafe { rand() } % 255;
                let rand_value2 = unsafe { rand() } % 255;
                let rand_value3 = unsafe { rand() } % 255;
                (rand_value1, rand_value2, rand_value3)
            }
            _ => self.n_rgb,
        };
    }

    pub fn reset(map: &mut Map, map_resource: &mut MapResource, event: &mut Event) {
        map.set_x(0f32);
        map.load_lvl(map_resource, event);
    }

    pub fn launch(&mut self) {
        self.c_rgb = (93, 148, 252);
    }

    pub fn enter(
        map: &mut Map,
        music_manager: &mut MusicManager,
        menu_manager: &mut MenuManager,
        map_resource: &mut MapResource,
        main_menu: &mut MainMenu,
        options_menu: &mut OptionsMenu,
        pause_menu: &mut PauseMenu,
        event: &mut Event,
    ) {
        MenuManager::reset_active_option_id(
            GameState::MainMenu,
            main_menu,
            options_menu,
            pause_menu,
        );
        menu_manager.set_view_id(GameState::MainMenu);
        Self::reset(map, map_resource, event);
        music_manager.stop_music();
    }

    pub fn set_active_menu_option(&mut self, val: i32) {
        self.menu.active_menu_option = val;
    }
}

impl LikeMenu for AboutMenu {
    fn draw(
        &mut self,
        text: &mut crate::text::Text,
        canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
        menu_manager: &mut super::MenuManager,
        _smb_logo: &mut crate::cimg::CIMG,
        _map: &mut crate::map::Map,
        _cfg: &mut CFG,
        _map_resource: &mut MapResource,
    ) {
        text.draw_ws_with_default_font_size(canvas, "SUPER MARIO V 1.03 - RUST AND SDL2", 150, 128);
        text.draw_ws_with_default_font_size(canvas, "AUTOR: JASON ZHANG", 150, 146);
        text.draw_ws_with_default_font_size(canvas, "INFORMATYKA INZ 2012-2016", 150, 188);
        text.draw_ws_with_default_font_size(canvas, "UNIWERSYTET SLASKI W KATOWICACH", 150, 206);
        text.draw_ws_with_default_font_size(canvas, "MAJ 2014", 150, 224);
        text.draw_ws_with_default_font_size(canvas, "WWW.LUKASZJAKOWSKI.PL", 150, 264);

        for option in self.menu.menu_options.iter() {
            text.draw_ws_with_default_font_size(
                canvas,
                option.text.clone(),
                option.xy.0,
                option.xy.1,
            );
        }

        let id = self.menu.active_menu_option as usize;
        let (x_offset, y_offset) = self.menu.menu_options[id].xy;
        menu_manager
            .active_menu_option
            .draw_with_offset(canvas, x_offset - 32, y_offset);
    }

    fn update(
        &mut self,
        map: &mut crate::map::Map,
        music_manager: &mut crate::music_manager::MusicManager,
        time_system: &sdl2::TimerSubsystem,
        _smb_logo: &mut crate::cimg::CIMG,
        player: &mut Player,
        map_resource: &mut MapResource,
    ) {
        let now = time_system.ticks();
        if now >= self.time + 35 {
            self.c_rgb = (
                self.get_color_step(self.c_rgb.0, self.n_rgb.0),
                self.get_color_step(self.c_rgb.1, self.n_rgb.1),
                self.get_color_step(self.c_rgb.2, self.n_rgb.2),
            );

            if self.color_step_id >= 15 || self.c_rgb.cmp(&self.n_rgb).is_eq() {
                self.next_color();
                self.color_step_id = 1;
            } else {
                self.color_step_id += 1;
            }

            let rand_value = unsafe { rand() } % 4;
            map.set_level_type(rand_value);

            loop {
                let rand_value = unsafe { rand() };
                if rand_value % 10 < 6 {
                    let rand_value1 = unsafe { rand() };
                    let rand_value2 = unsafe { rand() };
                    map.add_goombas(
                        -map.x as i32 + rand_value1 % (GAME_WIDTH as i32 + 128),
                        -32,
                        if rand_value2 % 2 == 0 {
                            Direction::Left
                        } else {
                            Direction::Right
                        },
                        map_resource,
                    );

                    let rand_value1 = unsafe { rand() };
                    let rand_value2 = unsafe { rand() };
                    map.add_goombas(
                        -map.x as i32 + rand_value1 % (GAME_WIDTH as i32 + 128),
                        -32,
                        if rand_value2 % 2 == 0 {
                            Direction::Left
                        } else {
                            Direction::Right
                        },
                        map_resource,
                    );

                    break;
                }

                let rand_value = unsafe { rand() };
                if rand_value % 10 < 8 {
                    let rand_value1 = unsafe { rand() };
                    let rand_value2 = unsafe { rand() };
                    map.add_koppa(
                        -map.x as i32 + rand_value1 % (GAME_WIDTH as i32 + 128),
                        -32,
                        0,
                        if rand_value2 % 2 == 0 {
                            Direction::Left
                        } else {
                            Direction::Right
                        },
                        map_resource,
                    );

                    let rand_value1 = unsafe { rand() };
                    let rand_value2 = unsafe { rand() };
                    map.add_koppa(
                        -map.x as i32 + rand_value1 % (GAME_WIDTH as i32 + 128),
                        -32,
                        0,
                        if rand_value2 % 2 == 0 {
                            Direction::Left
                        } else {
                            Direction::Right
                        },
                        map_resource,
                    );
                    break;
                }

                let rand_value = unsafe { rand() };
                if rand_value % 6 < 4 {
                    let rand_value1 = unsafe { rand() };
                    let rand_value2 = unsafe { rand() };
                    map.add_fire(
                        -map.x + (GAME_WIDTH + 128) as f32,
                        GAME_HEIGHT as f32 - 16f32 - (rand_value1 % 16 * 32) as f32,
                        GAME_HEIGHT as i32 - 16 - rand_value2 % 16 * 32,
                        map_resource,
                    );
                    break;
                }

                let rand_value = unsafe { rand() };
                if rand_value % 6 < 4 {
                    let rand_value1 = unsafe { rand() };
                    map.add_bullet_bill(
                        -map.x as i32 + (GAME_WIDTH + 128) as i32,
                        GAME_HEIGHT as i32 - 16 - (rand_value1 % 16 * 32),
                        1,
                        player,
                        music_manager,
                        map_resource,
                    );
                    break;
                }

                let rand_value1 = unsafe { rand() };
                let rand_value2 = unsafe { rand() };
                let rand_value3 = unsafe { rand() };
                let rand_value4 = unsafe { rand() };
                let rand_value5 = unsafe { rand() };
                map.add_fireball(
                    -map.x as i32 + rand_value1 % (GAME_WIDTH + 128) as i32 + 8,
                    GAME_HEIGHT as i32 - 16 - (rand_value2 % 16 * 32),
                    rand_value3 % 8 + 4 + 8,
                    rand_value4 % 360,
                    if rand_value5 % 2 == 0 {
                        Direction::Left
                    } else {
                        Direction::Right
                    },
                    map_resource,
                );
                break;
            }

            self.time = time_system.ticks();
        }

        match self.move_direction {
            Direction::Right => {
                if (GAME_WIDTH as f32 - map.x) as i32 >= (map.map_width - 20) * 32 {
                    self.move_direction = Direction::Left;
                }
            }
            Direction::Left => {
                if -map.x <= 0f32 {
                    self.move_direction = Direction::Right;
                }
            }
            _ => {}
        };

        let x = map.x
            + (4 * if self.move_direction.is_right() {
                -1
            } else {
                1
            }) as f32;
        map.set_x(x);
    }

    fn update_active_button(
        &mut self,
        direction: i32,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
        map: &mut Map,
    ) {
        self.menu
            .update_active_button(direction, music_manager, time_system, map);
    }
}
