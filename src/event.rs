use sdl2::{TimerSubsystem, render::Canvas, video::Window};

use crate::{
    cfg::{CFG, GAME_HEIGHT},
    enums::{
        AnimationType, ChunkState, Direction, EventState, EventType, GameState, LoadingState,
        MusicState,
    },
    map::{Map, MapResource},
    menu_manager::{MenuCompositor, MenuManager},
    music_manager::MusicManager,
    player::Player,
};

pub struct Event {
    step_id: u32,
    state: EventState,
    pub old_dir: Vec<AnimationType>,
    pub old_length: Vec<i32>,
    pub new_dir: Vec<AnimationType>,
    pub new_length: Vec<i32>,
    pub redraw_xy: Vec<(i32, i32)>,
    event_type_id: EventType,
    speed: i32,
    new_level_type: i32,
    new_map_x: i32,
    new_player_xy: (i32, i32),
    new_move_map: bool,
    time: u32,
    pub delay: i32,
    pub new_current_level: i32,
    pub in_event: bool,
    new_underwater: bool,
    end_game: bool,
}

impl Default for Event {
    fn default() -> Self {
        Event {
            delay: 0,
            new_underwater: false,
            end_game: false,
            time: 0,
            state: EventState::Old,
            step_id: 0,

            in_event: false,
            new_current_level: 0,
            new_dir: Vec::new(),
            new_length: Vec::new(),
            old_dir: Vec::new(),
            old_length: Vec::new(),
            redraw_xy: Vec::new(),
            new_level_type: 0,
            new_map_x: 0,
            new_move_map: false,
            new_player_xy: (0, 0),
            event_type_id: EventType::Normal,
            speed: 0,
        }
    }
}

impl Event {
    pub fn set_new_underwater(&mut self, underwater: bool) {
        self.new_underwater = underwater;
    }

    pub fn set_in_event(&mut self, val: bool) {
        self.in_event = val;
    }

    pub fn set_speed(&mut self, speed: i32) {
        self.speed = speed;
    }

    pub fn set_new_level_type(&mut self, val: i32) {
        self.new_level_type = val;
    }

    pub fn set_event_type_id(&mut self, id: EventType) {
        self.event_type_id = id;
    }

    pub fn set_delay(&mut self, val: i32) {
        self.delay = val;
    }

    pub fn set_new_current_level(&mut self, val: i32) {
        self.new_current_level = val;
    }

    pub fn set_new_map_x(&mut self, val: i32) {
        self.new_map_x = val;
    }

    pub fn set_new_player_xy(&mut self, xy: (i32, i32)) {
        self.new_player_xy = xy;
    }

    pub fn set_new_move_map(&mut self, val: bool) {
        self.new_move_map = val;
    }

    pub fn set_end_game(&mut self, val: bool) {
        self.end_game = val;
    }

    pub fn draw(&mut self, canvas: &mut Canvas<Window>, map: &mut Map) {
        for (x, y) in self.redraw_xy.iter() {
            if *x >= map.map_width {
                continue;
            }
            let target_block_id = map.get_map_block(*x, *y).block_id;
            let target_block = &mut map.block[target_block_id as usize];
            let x_offset = 32 * x + (map.x as i32);
            let y_offset = GAME_HEIGHT as i32 - 32 * y - 16;
            target_block.draw(canvas, x_offset, y_offset);
        }
    }

    pub fn animation(
        &mut self,
        map: &mut Map,
        player: &mut Player,
        time_system: &TimerSubsystem,
        music_manager: &mut MusicManager,
        menu_manager: &mut MenuManager,
        config: &mut CFG,
        menu_compositor: &mut MenuCompositor,
        map_resource: &mut MapResource,
    ) {
        match self.event_type_id {
            EventType::Normal => {
                self.normal(
                    map,
                    player,
                    time_system,
                    music_manager,
                    menu_manager,
                    config,
                    menu_compositor,
                    map_resource,
                );
            }
            EventType::End => {
                self.normal(
                    map,
                    player,
                    time_system,
                    music_manager,
                    menu_manager,
                    config,
                    menu_compositor,
                    map_resource,
                );
                self.end(map_resource);
            }
            EventType::BossEnd => {
                self.normal(
                    map,
                    player,
                    time_system,
                    music_manager,
                    menu_manager,
                    config,
                    menu_compositor,
                    map_resource,
                );
            }
        }
    }

    fn work_with_old_dir(
        &mut self,
        map: &mut Map,
        time_system: &TimerSubsystem,
        music_manager: &mut MusicManager,
        menu_manager: &mut MenuManager,
        player: &mut Player,
        menu_compositor: &mut MenuCompositor,
        map_resource: &mut MapResource,
        cfg: &mut CFG,
    ) {
        if self.old_length[self.step_id as usize] <= 0 {
            self.step_id += 1;
            self.time = time_system.ticks();
            return;
        }

        let animation_type = self.old_dir[self.step_id as usize];
        match animation_type {
            AnimationType::TOP => {
                player.set_y(player.y - self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
            }
            AnimationType::BOT => {
                player.set_y(player.y + self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
            }
            AnimationType::RIGHT => {
                player.set_x(player.x + self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
                player.move_animation(time_system);
                player.set_move_direction(Direction::Left);
            }
            AnimationType::RIGHTEND => {
                map.set_x(map.x - self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
                player.move_animation(time_system);
                player.set_move_direction(Direction::Left);
            }
            AnimationType::LEFT => {
                player.set_x(player.x - self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
                player.move_animation(time_system);
                player.set_move_direction(Direction::Right);
            }
            AnimationType::BOTRIGHTEND => {
                player.set_y(player.y + self.speed as f32);
                map.set_x(map.x + self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
                player.move_animation(time_system);
            }
            AnimationType::ENDBOT1 => {
                player.set_y(player.y + self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
                player.set_mario_sprite_id(10);
            }
            AnimationType::ENDBOT2 => {
                self.old_length[self.step_id as usize] -= self.speed;
                player.set_move_direction(Direction::Right);
            }
            AnimationType::ENDPOINTS => {
                if map.map_time > 0 {
                    map.set_map_time(map.map_time - 1);
                    player.set_score(player.score + 50);
                    if music_manager.music_stopped {
                        music_manager.play_the_music(MusicState::SCORERING);
                    }
                } else {
                    self.old_length[self.step_id as usize] = 0;
                    music_manager.stop_music();
                }
            }
            AnimationType::DEATHNOTHING => {
                self.old_length[self.step_id as usize] -= self.speed;
                player.set_mario_sprite_id(0);
            }
            AnimationType::DEATHTOP => {
                player.set_y(player.y - self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
                player.set_mario_sprite_id(0);
            }
            AnimationType::DEATHBOT => {
                player.set_y(player.y + self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
                player.set_mario_sprite_id(0);
            }
            AnimationType::NOTHING => {
                self.old_length[self.step_id as usize] -= 1;
            }
            AnimationType::PLAYPIPERIGHT => {
                player.set_x(player.x + self.speed as f32);
                self.old_length[self.step_id as usize] -= 1;
                music_manager.play_chunk(ChunkState::PIPE);
            }
            AnimationType::LOADINGMENU => {
                self.old_length[self.step_id as usize] -= 1;

                if self.old_length[self.step_id as usize] < 2 {
                    map.set_in_event(false);
                    self.in_event = false;
                    player.stop_move();

                    menu_compositor
                        .loading_menu
                        .set_loading_state(LoadingState::Loading);
                    menu_compositor.loading_menu.update_time(time_system);
                    menu_manager.set_view_id(GameState::GameLoading);
                }
            }
            AnimationType::GAMEOVER => {
                self.old_length[self.step_id as usize] -= 1;

                if self.old_length[self.step_id as usize] < 2 {
                    map.set_in_event(false);
                    self.in_event = false;
                    player.stop_move();

                    menu_compositor
                        .loading_menu
                        .set_loading_state(LoadingState::GameOver);
                    menu_compositor.loading_menu.update_time(time_system);
                    menu_manager.set_view_id(GameState::GameLoading);
                    music_manager.play_chunk(ChunkState::GAMEOVER);
                }
            }
            AnimationType::BOSSEND1 => {
                for i in (1..=map.map_width - 1).rev() {
                    let map_level = map.get_map_block_mut(i, 6);
                    if map_level.block_id == 82 {
                        map_level.set_block_id(0);
                        break;
                    }
                }

                map_resource.clear_platforms();
                music_manager.play_chunk(ChunkState::BRIDGEBREAK);
                self.old_length[self.step_id as usize] = 0;
                player.set_move_direction(Direction::Right);
            }
            AnimationType::BOSSEND2 => {
                for i in (1..=map.map_width - 1).rev() {
                    let map_level = map.get_map_block_mut(i, 5);
                    if map_level.block_id == 79 {
                        map_level.set_block_id(0);
                        break;
                    }
                }

                for i in (1..=map.map_width - 1).rev() {
                    let map_level = map.get_map_block_mut(i, 4);
                    if map_level.block_id == 76 {
                        map_level.set_block_id(0);
                        break;
                    }
                }

                music_manager.play_chunk(ChunkState::BRIDGEBREAK);
                self.old_length[self.step_id as usize] = 0;
            }
            AnimationType::BOSSEND3 => {
                for i in (1..=map.map_width - 1).rev() {
                    let map_level = map.get_map_block_mut(i, 4);
                    if map_level.block_id == 76 {
                        map_level.set_block_id(0);
                        break;
                    }
                }

                music_manager.play_chunk(ChunkState::BRIDGEBREAK);
                player.set_move_direction(Direction::Left);
                self.old_length[self.step_id as usize] = 0;
            }
            AnimationType::BOSSEND4 => {
                music_manager.play_chunk(ChunkState::BOWSERFALL);
                self.old_length[self.step_id as usize] = 0;
            }
            AnimationType::BOTRIGHTBOSS => {
                player.move_animation(time_system);
                player.player_physics(map, map_resource, music_manager, self, cfg, time_system);
                map.set_x(map.x - self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
            }
            AnimationType::BOSSTEXT1 => {
                let x = self.old_length[self.step_id as usize];
                let y = GAME_HEIGHT as i32 - 16 - 9 * 32;
                map.add_text(x, y, "THANK YOU MARIOz".to_string());
                self.old_length[self.step_id as usize] = 0;
            }
            AnimationType::BOSSTEXT2 => {
                let x = self.old_length[self.step_id as usize] + 16;
                let mut y = GAME_HEIGHT as i32 - 16 - 7 * 32;
                map.add_text(x, y, "BUT OUR PRINCESS IS IN".to_string());

                y = GAME_HEIGHT as i32 - 16 - 6 * 32;
                map.add_text(x, y, "ANOTHER CASTLEz".to_string());

                self.old_length[self.step_id as usize] = 0;
            }
            AnimationType::ENDGAMEBOSSTEXT1 => {
                let x = self.old_length[self.step_id as usize];
                let y = GAME_HEIGHT as i32 - 16 - 9 * 32;
                map.add_text(x, y, "THANK YOU MARIOz".to_string());
                self.old_length[self.step_id as usize] = 0;
            }
            AnimationType::ENDGAMEBOSSTEXT2 => {
                let x = self.old_length[self.step_id as usize] + 16;
                let y = GAME_HEIGHT as i32 - 16 - 7 * 32;
                map.add_text(x, y, "YOUR QUEST IS OVER.".to_string());
                self.old_length[self.step_id as usize] = 0;
            }
            AnimationType::MARIOSPRITE1 => {
                player.set_mario_sprite_id(1);
                self.old_length[self.step_id as usize] = 0;
            }
            AnimationType::VINE1 => {
                player.set_y(player.y - self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
                player.set_mario_sprite_id(10);
            }
            AnimationType::VINE2 => {
                player.set_y(player.y - self.speed as f32);
                self.old_length[self.step_id as usize] -= self.speed;
                player.set_mario_sprite_id(11);
            }
            AnimationType::VINESPAWN => {
                let x = self.old_length[self.step_id as usize];
                let y = 0;
                let block_id = if self.new_level_type == 0 || self.new_level_type == 4 {
                    34
                } else {
                    36
                };
                map.add_vine(x, y, 1, block_id, music_manager, map_resource);
                self.old_length[self.step_id as usize] = 0;
            }
            _ => {}
        };
    }

    fn work_with_end_game_state(
        &mut self,
        map: &mut Map,
        time_system: &TimerSubsystem,
        menu_manager: &mut MenuManager,
        config: &mut CFG,
        player: &mut Player,
        map_resource: &mut MapResource,
        menu_compositor: &mut MenuCompositor,
    ) {
        if self.end_game {
            map.reset_game_data(player, map_resource, self);
            menu_manager.set_view_id(GameState::MainMenu);
            map.set_in_event(false);
            player.stop_move();
            self.in_event = false;
            self.end_game = false;
            self.step_id = 0;
            config.key_space = false;
            return;
        }

        let now = time_system.ticks();
        if now >= self.time + self.delay as u32 {
            self.state = EventState::New;
            self.step_id = 0;
            self.new_level(
                map,
                player,
                menu_manager,
                time_system,
                menu_compositor,
                map_resource,
            );
            player.stop_move();

            if self.in_event {
                menu_compositor.loading_menu.update_time(time_system);
                menu_compositor
                    .loading_menu
                    .set_loading_state(LoadingState::Loading);
                menu_manager.set_view_id(GameState::GameLoading);
                map.start_level_animation(player, self);
                config.key_space = false;
            }
        }
    }

    fn work_with_new_dir(
        &mut self,
        player: &mut Player,
        time_system: &TimerSubsystem,
        music_manager: &mut MusicManager,
    ) {
        if self.new_length[self.step_id as usize] <= 0 {
            self.step_id += 1;
            return;
        }

        match self.new_dir[self.step_id as usize] {
            AnimationType::TOP => {
                player.set_y(player.y - self.speed as f32);
                self.new_length[self.step_id as usize] -= self.speed;
            }
            AnimationType::BOT => {
                player.set_y(player.y + self.speed as f32);
                self.new_length[self.step_id as usize] -= self.speed;
            }
            AnimationType::RIGHT => {
                player.set_x(player.x + self.speed as f32);
                player.move_animation(time_system);
                self.new_length[self.step_id as usize] -= self.speed;
            }
            AnimationType::LEFT => {
                player.set_x(player.x - self.speed as f32);
                player.move_animation(time_system);
                self.new_length[self.step_id as usize] -= self.speed;
            }
            AnimationType::PLAYPIPETOP => {
                music_manager.play_chunk(ChunkState::PIPE);
                self.new_length[self.step_id as usize] -= 1;
            }
            AnimationType::NOTHING => {
                self.new_length[self.step_id as usize] -= 1;
            }
            AnimationType::VINE1 => {
                player.set_y(player.y - self.speed as f32);
                player.set_mario_sprite_id(10);
                self.new_length[self.step_id as usize] -= self.speed;
            }
            AnimationType::VINE2 => {
                player.set_y(player.y - self.speed as f32);
                player.set_mario_sprite_id(11);
                self.new_length[self.step_id as usize] -= self.speed;
            }
            _ => {}
        };
    }

    fn normal(
        &mut self,
        map: &mut Map,
        player: &mut Player,
        time_system: &TimerSubsystem,
        music_manager: &mut MusicManager,
        menu_manager: &mut MenuManager,
        config: &mut CFG,
        menu_compositor: &mut MenuCompositor,
        map_resource: &mut MapResource,
    ) {
        match self.state {
            EventState::New => {
                if self.new_dir.len() > self.step_id as usize {
                    self.work_with_new_dir(player, time_system, music_manager);
                } else {
                    map.set_in_event(false);
                    player.stop_move();
                    music_manager.change_music(map, self, true, true);
                    self.in_event = false;
                    config.reset_keys();
                }
            }
            EventState::Old => {
                if self.old_dir.len() > self.step_id as usize {
                    self.work_with_old_dir(
                        map,
                        time_system,
                        music_manager,
                        menu_manager,
                        player,
                        menu_compositor,
                        map_resource,
                        config,
                    );
                } else {
                    self.work_with_end_game_state(
                        map,
                        time_system,
                        menu_manager,
                        config,
                        player,
                        map_resource,
                        menu_compositor,
                    );
                }
            }
        }
    }

    fn end(&mut self, map_resource: &mut MapResource) {
        match &mut map_resource.flag {
            Some(flag) => {
                if flag.xy.1 < GAME_HEIGHT as i32 - 16 - 3 * 32 - 4 {
                    flag.update();
                }
            }
            _ => {}
        }
    }

    pub fn new_level(
        &mut self,
        map: &mut Map,
        player: &mut Player,
        menu_manager: &mut MenuManager,
        time_system: &TimerSubsystem,
        menu_compositor: &mut MenuCompositor,
        map_resource: &mut MapResource,
    ) {
        player.set_x(self.new_player_xy.0 as f32);
        player.set_y(self.new_player_xy.1 as f32);

        map.set_x(self.new_map_x as f32);
        map.set_move_map(self.new_move_map);
        map.set_level_type(self.new_level_type);
        map.set_underwater(self.new_underwater);

        if map.current_level_id != self.new_current_level {
            menu_compositor.loading_menu.update_time(time_system);
            menu_compositor
                .loading_menu
                .set_loading_state(LoadingState::Loading);
            menu_manager.set_view_id(GameState::GameLoading);
            player.set_coins(0);
        }
        map.set_current_level_id(self.new_current_level, map_resource, self);

        if self.new_underwater {
            player.reset_run();
        }

        map_resource.lock_minions(time_system);
    }

    pub fn reset_data(&mut self) {
        self.new_dir.clear();
        self.new_length.clear();
        self.old_dir.clear();
        self.old_length.clear();
        self.redraw_xy.clear();

        self.event_type_id = EventType::Normal;
        self.state = EventState::Old;
        self.step_id = 0;
        self.in_event = false;
        self.end_game = false;
        self.new_underwater = false;
    }

    pub fn reset_redraw(&mut self) {
        self.redraw_xy.clear();
    }
}
