use std::collections::HashSet;

use sdl2::TimerSubsystem;
use sdl2::libc::{srand, time};
use sdl2::render::{Canvas, TextureCreator};
use sdl2::video::{Window, WindowContext};

use crate::block::Block;
use crate::cfg::{CFG, GAME_HEIGHT, GAME_WIDTH};
use crate::enums::{AnimationType, ChunkState, Direction, EventType, GameState, PipeState};
use crate::event::Event;
use crate::map_level::MapLevel;
use crate::menu_manager::{MenuCompositor, MenuManager};
use crate::music_manager::MusicManager;
use crate::objects::{
    Beetle, BlockDebris, Bowser, Bubble, BulletBill, BulletBillSpawner, Cheep, CheepSpawner, Coin,
    Fire, Fireball, Flag, Flower, Goombas, Hammer, HammerBro, Koppa, Lakito, LevelText, LikeMinion,
    Minion, MushRoom, Pipe, Plant, Platform, PlayerFireball, Points, Spikey, Spring, Squid, Star,
    Toad, Upfire, Vine,
};
use crate::player::Player;
use crate::sprite::Sprite;
use crate::text::Text;

pub struct MapResource {
    pub l_minion: Vec<Vec<Box<dyn LikeMinion>>>,
    pub l_minion_list_size: i32,
    pub block_debris: Vec<BlockDebris>,
    pub platform: Vec<Platform>,
    pub coin: Vec<Coin>,
    pub flag: Option<Flag>,
}

impl MapResource {
    pub fn new() -> Self {
        Self {
            l_minion: Vec::new(),
            l_minion_list_size: 0,
            block_debris: Vec::new(),
            platform: Vec::new(),
            coin: Vec::new(),
            flag: None,
        }
    }

    pub fn get_platform(&self, id: i32) -> &Platform {
        &self.platform[id as usize]
    }

    pub fn get_platform_mut(&mut self, id: i32) -> &mut Platform {
        &mut self.platform[id as usize]
    }

    pub fn clear_platforms(&mut self) {
        self.platform.clear();
    }

    pub fn clear_minions(&mut self) {
        for minion in self.l_minion.iter_mut() {
            minion.clear();
        }

        self.clear_platforms();
    }

    pub fn lock_minions(&mut self, time_system: &TimerSubsystem) {
        for container in self.l_minion.iter_mut() {
            for minion in container.iter_mut() {
                minion.lock_minion(time_system);
            }
        }
    }
    pub fn update_minions(
        &mut self,
        map: &mut Map,
        player: &mut Player,
        music_manager: &mut MusicManager,
        cfg: &mut CFG,
        time_system: &TimerSubsystem,
    ) {
        for i in 0..(self.l_minion_list_size) {
            let end = self.l_minion[i as usize].len();
            let v = i as usize;
            for j in 0..end {
                // Minion有不同的实现，在一些Minion的update里，
                // 会调用map_resource往l_minion里增加元素，形成
                // 同一时间，对map_resource存在两个mutable引用，
                // 为了解决这个问题，使用std::mem::replace将同一个
                // mutable引用拆成两个不同的mutable引用，此时，
                // minion和map_resource就是两个独立的mutable引用。
                let mut minion =
                    std::mem::replace(&mut self.l_minion[v][j], Box::new(Minion::default()));
                if minion.update_minion(map, player) {
                    minion.update(map, music_manager, time_system, player, cfg, self);
                }
                self.l_minion[v][j] = minion;
            }
        }

        let mut removed_item_index_set = HashSet::<usize>::new();

        // 删除无用的minion:
        // 被超级马力奥踩死的蘑菇怪，被超级马力奥吃下的星星，
        // 命中蘑菇怪的子弹等等
        for i in 0..(self.l_minion_list_size) {
            let end = self.l_minion[i as usize].len();
            for j in 0..end {
                let ref l_minion_i_j = self.l_minion[i as usize][j];
                if !l_minion_i_j.get_minion_spawned() {
                    continue;
                }
                if l_minion_i_j.get_minion_state() == -1 {
                    removed_item_index_set.insert(j);
                }
                let val = l_minion_i_j.get_xy().0 as i32 / 160;
                if val != i {
                    removed_item_index_set.insert(j);
                    let minion = std::mem::replace(
                        &mut self.l_minion[i as usize][j],
                        Box::new(Minion::default()),
                    );
                    self.l_minion[val as usize].push(minion);
                }
            }

            let vec = std::mem::replace(&mut self.l_minion[i as usize], Vec::new());
            self.l_minion[i as usize] = vec
                .into_iter()
                .enumerate()
                .filter(|(j, _)| {
                    // 把需要删除的过滤掉
                    !removed_item_index_set.contains(j)
                })
                .map(|(_, val)| val)
                .collect();

            removed_item_index_set.clear();
        }

        removed_item_index_set.clear();

        // update bubble and remove dead bubble
        for (i, bubble) in map.bubble.iter_mut().enumerate() {
            bubble.update();
            if bubble.destroy {
                removed_item_index_set.insert(i);
            }
        }

        let bubble_vec = std::mem::replace(&mut map.bubble, Vec::new());
        map.bubble = bubble_vec
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !removed_item_index_set.contains(i))
            .map(|(_, bubble)| bubble)
            .collect();

        removed_item_index_set.clear();
    }
}

pub struct Map<'a> {
    pub x: f32,
    pub y: f32,

    block_size: i32,
    pub block: Vec<Block<'a>>,

    v_minion_size: i32,
    v_minion: Vec<Block<'a>>,

    pub map_width: i32,
    pub map_height: i32,
    pub l_map: Vec<Vec<MapLevel>>,

    level_text: Vec<LevelText>,
    pub bubble: Vec<Bubble>,

    pub current_level_id: i32,
    pub level_type: i32,
    pub underwater: bool,
    spawn_point_id: i32,
    pub move_map: bool,
    frame_id: i32,
    pub map_time: i32,
    pub in_event: bool,
    pub draw_lines: bool,

    points: Vec<Points>,
    pipe: Vec<Pipe>,
    pub btp: bool,
}

impl<'a> Map<'a> {
    pub fn new() -> Self {
        let map = Map {
            x: 0.0,
            y: 0.0,
            block_size: 0,
            block: Vec::new(),
            v_minion_size: 0,
            v_minion: Vec::new(),
            map_width: 0,
            map_height: 0,
            l_map: Vec::new(),
            level_text: Vec::new(),
            bubble: Vec::new(),
            current_level_id: 0,
            level_type: 0,
            underwater: false,
            spawn_point_id: 0,
            move_map: true,
            frame_id: 0,
            map_time: 0,
            in_event: false,
            draw_lines: false,
            points: Vec::new(),
            pipe: Vec::new(),
            btp: false,
        };

        unsafe {
            srand(time(std::ptr::null_mut()) as u32);
        };

        map
    }

    /// 加载游戏里的Sprite
    pub fn load_game_data(&mut self, creator: &'a TextureCreator<WindowContext>) {
        self.block = [
            (
                0,
                false,
                true,
                false,
                false,
                Sprite::from(creator, vec!["transp"], vec![0], false),
            ),
            (
                1,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["gnd_red_1"], vec![0], false),
            ),
            (
                2,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["coin_0", "coin_2", "coin_1", "coin_2"],
                    vec![300, 30, 130, 140],
                    false,
                ),
            ),
            (
                3,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["bush_center_0"], vec![0], false),
            ),
            (
                4,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["bush_center_1"], vec![0], false),
            ),
            (
                5,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["bush_left"], vec![0], false),
            ),
            (
                6,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["bush_right"], vec![0], false),
            ),
            (
                7,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["bush_top"], vec![0], false),
            ),
            (
                8,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["blockq_0", "blockq_2", "blockq_1", "blockq_2"],
                    vec![300, 30, 130, 140],
                    false,
                ),
            ),
            (
                9,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["blockq_used"], vec![0], false),
            ),
            (
                10,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["grass_left"], vec![0], false),
            ),
            (
                11,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["grass_center"], vec![0], false),
            ),
            (
                12,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["grass_right"], vec![0], false),
            ),
            (
                13,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["brickred"], vec![0], false),
            ),
            (
                14,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["cloud_left_bot"], vec![0], false),
            ),
            (
                15,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["cloud_left_top"], vec![0], false),
            ),
            (
                16,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["cloud_center_bot"], vec![0], false),
            ),
            (
                17,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["cloud_center_top"], vec![0], false),
            ),
            (
                18,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["cloud_right_bot"], vec![0], false),
            ),
            (
                19,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["cloud_right_top"], vec![0], false),
            ),
            (
                20,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe_left_bot"], vec![0], false),
            ),
            (
                21,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe_left_top"], vec![0], false),
            ),
            (
                22,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe_right_bot"], vec![0], false),
            ),
            (
                23,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe_right_top"], vec![0], false),
            ),
            (
                24,
                true,
                false,
                true,
                false,
                Sprite::from(creator, vec!["transp"], vec![0], false),
            ),
            (
                25,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["gnd_red2"], vec![0], false),
            ),
            (
                26,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["gnd1"], vec![0], false),
            ),
            (
                27,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["gnd1_2"], vec![0], false),
            ),
            (
                28,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["brick1"], vec![0], false),
            ),
            (
                29,
                false,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["coin_use0", "coin_use2", "coin_use1", "coin_use2"],
                    vec![300, 30, 130, 140],
                    false,
                ),
            ),
            (
                30,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe1_left_bot"], vec![0], false),
            ),
            (
                31,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe1_left_top"], vec![0], false),
            ),
            (
                32,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe1_right_bot"], vec![0], false),
            ),
            (
                33,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe1_right_top"], vec![0], false),
            ),
            (
                34,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe1_hor_bot_right"], vec![0], false),
            ),
            (
                35,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe1_hor_top_center"], vec![0], false),
            ),
            (
                36,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe1_hor_top_left"], vec![0], false),
            ),
            (
                37,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe1_hor_bot_center"], vec![0], false),
            ),
            (
                38,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe1_hor_bot_left"], vec![0], false),
            ),
            (
                39,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe1_hor_top_right"], vec![0], false),
            ),
            (
                40,
                false,
                false,
                true,
                true,
                Sprite::from(creator, vec!["end0_l"], vec![0], false),
            ),
            (
                41,
                false,
                false,
                true,
                true,
                Sprite::from(creator, vec!["end0_dot"], vec![0], false),
            ),
            (
                42,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["end0_flag"], vec![0], false),
            ),
            (
                43,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle0_brick"], vec![0], false),
            ),
            (
                44,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle0_top0"], vec![0], false),
            ),
            (
                45,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle0_top1"], vec![0], false),
            ),
            (
                46,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle0_center_center_top"], vec![0], false),
            ),
            (
                47,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle0_center_center"], vec![0], false),
            ),
            (
                48,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle0_center_left"], vec![0], false),
            ),
            (
                49,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle0_center_right"], vec![0], false),
            ),
            (
                50,
                false,
                false,
                false,
                true,
                Sprite::from(
                    creator,
                    vec!["coin_an0", "coin_an1", "coin_an2", "coin_an3"],
                    vec![0, 0, 0, 0],
                    false,
                ),
            ),
            (
                51,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle_flag"], vec![0], false),
            ),
            (
                52,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["firework0"], vec![0], false),
            ),
            (
                53,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["firework1"], vec![0], false),
            ),
            (
                54,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["firework2"], vec![0], false),
            ),
            (
                55,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["blockq1_0", "blockq1_2", "blockq1_1", "blockq1_2"],
                    vec![300, 30, 130, 140],
                    false,
                ),
            ),
            (
                56,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["blockq1_used"], vec![0], false),
            ),
            (
                57,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["coin1_0", "coin1_2", "coin1_1", "coin1_2"],
                    vec![300, 30, 130, 140],
                    false,
                ),
            ),
            (
                58,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe_hor_bot_right"], vec![0], false),
            ),
            (
                59,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe_hor_top_center"], vec![0], false),
            ),
            (
                60,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe_hor_top_left"], vec![0], false),
            ),
            (
                61,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe_hor_bot_center"], vec![0], false),
            ),
            (
                62,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe_hor_bot_left"], vec![0], false),
            ),
            (
                63,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe_hor_top_right"], vec![0], false),
            ),
            (
                64,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["block_debris0"], vec![0], false),
            ),
            (
                65,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["block_debris1"], vec![0], false),
            ),
            (
                66,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["block_debris2"], vec![0], false),
            ),
            (
                67,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_left"], vec![0], false),
            ),
            (
                68,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_center"], vec![0], false),
            ),
            (
                69,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_right"], vec![0], false),
            ),
            (
                70,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_bot"], vec![0], false),
            ),
            (
                71,
                false,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["coin_use00", "coin_use02", "coin_use01", "coin_use02"],
                    vec![300, 30, 130, 140],
                    false,
                ),
            ),
            (
                72,
                false,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["coin_use20", "coin_use22", "coin_use21", "coin_use22"],
                    vec![300, 30, 130, 140],
                    false,
                ),
            ),
            (
                73,
                false,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["coin_use30", "coin_use32", "coin_use31", "coin_use32"],
                    vec![300, 30, 130, 140],
                    false,
                ),
            ),
            (
                74,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["platform"], vec![0], false),
            ),
            (
                75,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["gnd_4"], vec![0], false),
            ),
            (
                76,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["bridge_0"], vec![0], false),
            ),
            (
                77,
                false,
                true,
                false,
                true,
                Sprite::from(creator, vec!["lava_0"], vec![0], false),
            ),
            (
                78,
                false,
                true,
                false,
                true,
                Sprite::from(creator, vec!["lava_1"], vec![0], false),
            ),
            (
                79,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["bridge_1"], vec![0], false),
            ),
            (
                80,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["blockq2_used"], vec![0], false),
            ),
            (
                81,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["brick2"], vec![0], false),
            ),
            (
                82,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["axe_0", "axe_1", "axe_2"],
                    vec![255, 255, 200],
                    false,
                ),
            ),
            (
                83,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["transp"], vec![0], false),
            ),
            (
                84,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["tree_1"], vec![0], false),
            ),
            (
                85,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["tree_2"], vec![0], false),
            ),
            (
                86,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["tree_3"], vec![0], false),
            ),
            (
                87,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["tree1_1"], vec![0], false),
            ),
            (
                88,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["tree1_2"], vec![0], false),
            ),
            (
                89,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["tree1_3"], vec![0], false),
            ),
            (
                90,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["fence"], vec![0], false),
            ),
            (
                91,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["tree_0"], vec![0], false),
            ),
            (
                92,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["uw_0"], vec![0], false),
            ),
            (
                93,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["uw_1"], vec![0], false),
            ),
            (
                94,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["water_0"], vec![0], false),
            ),
            (
                95,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["water_1"], vec![0], false),
            ),
            (
                96,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["bubble"], vec![0], false),
            ),
            (
                97,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe2_left_bot"], vec![0], false),
            ),
            (
                98,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe2_left_top"], vec![0], false),
            ),
            (
                99,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe2_right_bot"], vec![0], false),
            ),
            (
                100,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe2_right_top"], vec![0], false),
            ),
            (
                101,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe2_hor_bot_right"], vec![0], false),
            ),
            (
                102,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe2_hor_top_center"], vec![0], false),
            ),
            (
                103,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe2_hor_top_left"], vec![0], false),
            ),
            (
                104,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe2_hor_bot_center"], vec![0], false),
            ),
            (
                105,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe2_hor_bot_left"], vec![0], false),
            ),
            (
                106,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe2_hor_top_right"], vec![0], false),
            ),
            (
                107,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["bridge2"], vec![0], false),
            ),
            (
                108,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["bridge3"], vec![0], false),
            ),
            (
                109,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["platform1"], vec![0], false),
            ),
            (
                110,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["water_2"], vec![0], false),
            ),
            (
                111,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["water_3"], vec![0], false),
            ),
            (
                112,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe3_left_bot"], vec![0], false),
            ),
            (
                113,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe3_left_top"], vec![0], false),
            ),
            (
                114,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe3_right_bot"], vec![0], false),
            ),
            (
                115,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe3_right_top"], vec![0], false),
            ),
            (
                116,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe3_hor_bot_right"], vec![0], false),
            ),
            (
                117,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe3_hor_top_center"], vec![0], false),
            ),
            (
                118,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe3_hor_top_left"], vec![0], false),
            ),
            (
                119,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe3_hor_bot_center"], vec![0], false),
            ),
            (
                120,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe3_hor_bot_left"], vec![0], false),
            ),
            (
                121,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe3_hor_top_right"], vec![0], false),
            ),
            (
                122,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["bridge4"], vec![0], false),
            ),
            (
                123,
                false,
                false,
                true,
                true,
                Sprite::from(creator, vec!["end1_l"], vec![0], false),
            ),
            (
                124,
                false,
                false,
                true,
                true,
                Sprite::from(creator, vec!["end1_dot"], vec![0], false),
            ),
            (
                125,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["bonus"], vec![0], false),
            ),
            (
                126,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["platformbonus"], vec![0], false),
            ),
            (
                127,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["transp"], vec![0], false),
            ),
            (
                128,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["brickred"], vec![0], false),
            ),
            (
                129,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["brick1"], vec![0], false),
            ),
            (
                130,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["vine"], vec![0], false),
            ),
            (
                131,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["vine1"], vec![0], false),
            ),
            (
                132,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["seesaw_0"], vec![0], false),
            ),
            (
                133,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["seesaw_1"], vec![0], false),
            ),
            (
                134,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["seesaw_2"], vec![0], false),
            ),
            (
                135,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["seesaw_3"], vec![0], false),
            ),
            (
                136,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe4_left_bot"], vec![0], false),
            ),
            (
                137,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe4_left_top"], vec![0], false),
            ),
            (
                138,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe4_right_bot"], vec![0], false),
            ),
            (
                139,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe4_right_top"], vec![0], false),
            ),
            (
                140,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_left1"], vec![0], false),
            ),
            (
                141,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_center1"], vec![0], false),
            ),
            (
                142,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_right1"], vec![0], false),
            ),
            (
                143,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_bot0"], vec![0], false),
            ),
            (
                144,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_bot1"], vec![0], false),
            ),
            (
                145,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["b_top"], vec![0], false),
            ),
            (
                146,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["b_top1"], vec![0], false),
            ),
            (
                147,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["b_bot"], vec![0], false),
            ),
            (
                148,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["cloud_left_bot1"], vec![0], false),
            ),
            (
                149,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["cloud_center_bot1"], vec![0], false),
            ),
            (
                150,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["cloud_center_top1"], vec![0], false),
            ),
            (
                151,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_left2"], vec![0], false),
            ),
            (
                152,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_center2"], vec![0], false),
            ),
            (
                153,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_right2"], vec![0], false),
            ),
            (
                154,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["t_bot2"], vec![0], false),
            ),
            (
                155,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle1_brick"], vec![0], false),
            ),
            (
                156,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle1_top0"], vec![0], false),
            ),
            (
                157,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle1_top1"], vec![0], false),
            ),
            (
                158,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle1_center_center_top"], vec![0], false),
            ),
            (
                159,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle1_center_center"], vec![0], false),
            ),
            (
                160,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle1_center_left"], vec![0], false),
            ),
            (
                161,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["castle1_center_right"], vec![0], false),
            ),
            (
                162,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["seesaw1_0"], vec![0], false),
            ),
            (
                163,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["seesaw1_1"], vec![0], false),
            ),
            (
                164,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["seesaw1_2"], vec![0], false),
            ),
            (
                165,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["seesaw1_3"], vec![0], false),
            ),
            (
                166,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["gnd2"], vec![0], false),
            ),
            (
                167,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["gnd2_2"], vec![0], false),
            ),
            (
                168,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["end1_flag"], vec![0], false),
            ),
            (
                169,
                false,
                false,
                true,
                true,
                Sprite::from(creator, vec!["transp"], vec![0], false),
            ),
            (
                170,
                false,
                false,
                true,
                true,
                Sprite::from(creator, vec!["transp"], vec![0], false),
            ),
            (
                171,
                false,
                false,
                true,
                true,
                Sprite::from(creator, vec!["transp"], vec![0], false),
            ),
            (
                172,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe5_left_bot"], vec![0], false),
            ),
            (
                173,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe5_left_top"], vec![0], false),
            ),
            (
                174,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe5_right_bot"], vec![0], false),
            ),
            (
                175,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe5_right_top"], vec![0], false),
            ),
            (
                176,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe6_left_bot"], vec![0], false),
            ),
            (
                177,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe6_left_top"], vec![0], false),
            ),
            (
                178,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["pipe6_right_bot"], vec![0], false),
            ),
            (
                179,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["pipe6_right_top"], vec![0], false),
            ),
            (
                180,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["crown"], vec![0], false),
            ),
            (
                181,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["gnd_5"], vec![0], false),
            ),
            (
                182,
                false,
                false,
                true,
                true,
                Sprite::from(creator, vec!["transp"], vec![0], false),
            ),
        ]
        .into_iter()
        .map(|(block_id, collision, death, using, visible, sprite)| {
            Block::from(block_id, collision, death, using, visible, sprite)
        })
        .collect();

        self.v_minion = [
            (
                0,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["goombas_0", "goombas_1"],
                    vec![200, 200],
                    false,
                ),
            ),
            (
                1,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["goombas_ded"], vec![0], false),
            ),
            (
                2,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["mushroom"], vec![0], false),
            ),
            (
                3,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["mushroom_1up"], vec![0], false),
            ),
            (
                4,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["koopa_0", "koopa_1"], vec![200, 200], false),
            ),
            (
                5,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["koopa_ded"], vec![0], false),
            ),
            (
                6,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["flower0", "flower1", "flower2", "flower3"],
                    vec![50, 50, 50, 50],
                    false,
                ),
            ),
            (
                7,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["koopa_2", "koopa_3"], vec![200, 200], false),
            ),
            (
                8,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["goombas1_0", "goombas1_1"],
                    vec![200, 200],
                    false,
                ),
            ),
            (
                9,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["goombas1_ded"], vec![0], false),
            ),
            (
                10,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["goombas2_0", "goombas2_1"],
                    vec![200, 200],
                    false,
                ),
            ),
            (
                11,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["goombas2_ded"], vec![0], false),
            ),
            (
                12,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["koopa1_0", "koopa1_1"], vec![200, 200], false),
            ),
            (
                13,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["koopa1_ded"], vec![0], false),
            ),
            (
                14,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["koopa1_2", "koopa1_3"], vec![200, 200], false),
            ),
            (
                15,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["koopa2_0", "koopa2_1"], vec![200, 200], false),
            ),
            (
                16,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["koopa2_ded"], vec![0], false),
            ),
            (
                17,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["koopa2_2", "koopa2_3"], vec![200, 200], false),
            ),
            (
                18,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["plant_0", "plant_1"], vec![125, 125], false),
            ),
            (
                19,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["plant_0", "plant_1"], vec![125, 125], false),
            ),
            (
                20,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["bowser0", "bowser1"], vec![285, 285], false),
            ),
            (
                21,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["bowser2", "bowser3"], vec![285, 285], false),
            ),
            (
                22,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["fire_0", "fire_1"], vec![35, 35], false),
            ),
            (
                23,
                true,
                false,
                false,
                true,
                Sprite::from(
                    creator,
                    vec!["fireball_0", "fireball_1", "fireball_2", "fireball_3"],
                    vec![75, 75, 75, 75],
                    false,
                ),
            ),
            (
                24,
                true,
                false,
                false,
                true,
                Sprite::from(
                    creator,
                    vec!["star_0", "star_1", "star_2", "star_3"],
                    vec![75, 75, 75, 75],
                    false,
                ),
            ),
            (
                25,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["mushroom1_1up"], vec![0], false),
            ),
            (
                26,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["toad"], vec![0], false),
            ),
            (
                27,
                false,
                false,
                false,
                true,
                Sprite::from(creator, vec!["peach"], vec![0], false),
            ),
            (
                28,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["squid0"], vec![0], false),
            ),
            (
                29,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["squid1"], vec![0], false),
            ),
            (
                30,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["cheep0", "cheep1"], vec![120, 120], false),
            ),
            (
                31,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["cheep2", "cheep3"], vec![110, 110], false),
            ),
            (
                32,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["upfire"], vec![0], false),
            ),
            (
                33,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["vine_top"], vec![0], false),
            ),
            (
                34,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["vine"], vec![0], false),
            ),
            (
                35,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["vine1_top"], vec![0], false),
            ),
            (
                36,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["vine1"], vec![0], false),
            ),
            (
                37,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["spring_0"], vec![0], false),
            ),
            (
                38,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["spring_1"], vec![0], false),
            ),
            (
                39,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["spring_2"], vec![0], false),
            ),
            (
                40,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["spring1_0"], vec![0], false),
            ),
            (
                41,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["spring1_1"], vec![0], false),
            ),
            (
                42,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["spring1_2"], vec![0], false),
            ),
            (
                43,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["hammerbro_0", "hammerbro_1"],
                    vec![175, 175],
                    false,
                ),
            ),
            (
                44,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["hammerbro_2", "hammerbro_3"],
                    vec![155, 155],
                    false,
                ),
            ),
            (
                45,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["hammerbro1_0", "hammerbro1_1"],
                    vec![175, 175],
                    false,
                ),
            ),
            (
                46,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["hammerbro1_2", "hammerbro1_3"],
                    vec![155, 155],
                    false,
                ),
            ),
            (
                47,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["hammer_0", "hammer_1", "hammer_2", "hammer_3"],
                    vec![95, 95, 95, 95],
                    false,
                ),
            ),
            (
                48,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["hammer1_0", "hammer1_1", "hammer1_2", "hammer1_3"],
                    vec![95, 95, 95, 95],
                    false,
                ),
            ),
            (
                49,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["lakito_0"], vec![0], false),
            ),
            (
                50,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["lakito_1"], vec![0], false),
            ),
            (
                51,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["spikey0_0", "spikey0_1"],
                    vec![135, 135],
                    false,
                ),
            ),
            (
                52,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["spikey1_0", "spikey1_1"], vec![75, 75], false),
            ),
            (
                53,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["beetle_0", "beetle_1"], vec![155, 155], false),
            ),
            (
                54,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["beetle_2"], vec![0], false),
            ),
            (
                55,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["beetle1_0", "beetle1_1"],
                    vec![155, 155],
                    false,
                ),
            ),
            (
                56,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["beetle1_2"], vec![0], false),
            ),
            (
                57,
                true,
                false,
                true,
                true,
                Sprite::from(
                    creator,
                    vec!["beetle2_0", "beetle2_1"],
                    vec![155, 155],
                    false,
                ),
            ),
            (
                58,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["beetle2_2"], vec![0], false),
            ),
            (
                59,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["bulletbill"], vec![0], false),
            ),
            (
                60,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["bulletbill1"], vec![0], false),
            ),
            (
                61,
                true,
                false,
                true,
                true,
                Sprite::from(creator, vec!["hammer1_0"], vec![0], false),
            ),
            (
                62,
                true,
                false,
                false,
                true,
                Sprite::from(
                    creator,
                    vec!["fireball_0", "fireball_1", "fireball_2", "fireball_3"],
                    vec![155, 155, 155, 155],
                    false,
                ),
            ),
            (
                63,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["firework0"], vec![0], false),
            ),
            (
                64,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["firework1"], vec![0], false),
            ),
            (
                65,
                true,
                false,
                false,
                true,
                Sprite::from(creator, vec!["firework1"], vec![0], false),
            ),
        ]
        .into_iter()
        .map(|(block_id, collision, death, using, visible, sprite)| {
            Block::from(block_id, collision, death, using, visible, sprite)
        })
        .collect();

        self.block_size = self.block.len() as i32;
        self.v_minion_size = self.v_minion.len() as i32;
    }

    #[inline]
    pub fn get_list_id(&self, x: i32) -> i32 {
        x / 160
    }

    pub fn get_num_of_spawn_points(&self) -> i32 {
        match self.current_level_id {
            0..6 => 2,
            8..11 => 2,
            13 | 14 => 2,
            16..=18 => 2,
            20..=22 => 2,
            24..=26 => 2,
            _ => 1,
        }
    }

    pub fn get_block(&self, id: i32) -> &Block<'a> {
        &self.block[id as usize]
    }

    pub fn get_block_mut(&mut self, id: i32) -> &mut Block<'a> {
        &mut self.block[id as usize]
    }

    pub fn current_level_type(&self) -> i32 {
        self.level_type
    }

    pub fn get_block_id(&self, x: i32, y: i32) -> (i32, i32) {
        let x = if x < 0 { 0 } else { (x / 32) as i32 };
        let y = if y > (GAME_HEIGHT as i32) - 16 {
            0
        } else {
            ((GAME_HEIGHT as i32 - 16 - y + 32) / 32) as i32
        };
        (x, y)
    }

    pub fn get_block_id_x(&self, x: i32) -> i32 {
        if x < 0 { 0 } else { (x / 32) as i32 }
    }

    pub fn get_block_id_y(&self, y: i32) -> i32 {
        if y > GAME_HEIGHT as i32 - 16 {
            0
        } else {
            (GAME_HEIGHT as i32 - 16 - y + 32) / 32
        }
    }

    pub fn get_spawn_point_x(&self, id: i32) -> i32 {
        match self.current_level_id {
            0 => match id {
                0 => 84,
                1 => 82 * 32,
                _ => 64,
            },
            1 => match id {
                0 => 84,
                1 => 89 * 32,
                _ => 64,
            },
            2 => match id {
                0 => 84,
                1 => 66 * 32,
                _ => 64,
            },
            3 => 64,
            4 => match id {
                0 => 84,
                1 => 98 * 32,
                _ => 64,
            },
            5 => match id {
                0 => 84,
                1 => 86 * 32,
                _ => 64,
            },
            6 => match id {
                0 => 84,
                1 => 114 * 32,
                _ => 64,
            },
            7 => 64,
            8 => match id {
                1 => 90 * 32,
                _ => 84,
            },
            10 => match id {
                1 => 66 * 32,
                _ => 84,
            },
            13 => match id {
                1 => 95 * 32,
                _ => 84,
            },
            14 => match id {
                1 => 65 * 32,
                _ => 84,
            },
            16 => match id {
                1 => 97 * 32,
                _ => 84,
            },
            17 => match id {
                0 => 84 + 80 * 32,
                1 => 177 * 32,
                _ => 84,
            },
            18 => match id {
                1 => 66 * 32,
                _ => 84,
            },
            21 => match id {
                0 => 84 + 85 * 32,
                1 => 183 * 32,
                _ => 84,
            },
            9 | 20 | 22 | 24 => match id {
                1 => 98 * 32,
                _ => 84,
            },
            25 => match id {
                1 => 86 * 32,
                _ => 84,
            },
            26 => match id {
                1 => 113 * 32,
                _ => 84,
            },
            _ => 84,
        }
    }

    pub fn get_spawn_point_y(&self, id: i32, player: &Player) -> i32 {
        match self.current_level_id {
            1 | 5 | 25 => match id {
                0 => 64,
                1 => GAME_HEIGHT as i32 - 48 - player.hit_box_y(),
                _ => 150,
            },
            3 | 7 | 11 | 15 | 19 | 23 | 27 | 31 => 150,
            _ => GAME_HEIGHT as i32 - 48 - player.hit_box_y(),
        }
    }

    pub fn set_x(&mut self, x: f32) {
        self.x = x;
    }

    pub fn set_move_map(&mut self, move_map: bool) {
        self.move_map = move_map;
    }

    pub fn set_current_level_id(
        &mut self,
        level_id: i32,
        map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        if self.current_level_id != level_id {
            self.current_level_id = level_id;
            event.reset_redraw();
            self.load_lvl(map_resource, event);
            self.spawn_point_id = 0;
        }
        self.current_level_id = level_id;
    }

    pub fn set_underwater(&mut self, underwater: bool) {
        self.underwater = underwater;
    }

    pub fn set_level_type(&mut self, level_type: i32) {
        self.level_type = level_type;
    }

    pub fn set_spawn_point(&mut self, player: &mut Player) {
        let x = self.get_spawn_point_x(self.spawn_point_id) as f32;

        if x > (6 * 32) as f32 {
            self.x = -(x - (6 * 32) as f32);
            player.set_x((6 * 32) as f32);
            player.set_y(self.get_spawn_point_y(self.spawn_point_id, player) as f32);
        } else {
            self.x = 0 as f32;
            player.set_x(x);
            player.set_y(self.get_spawn_point_y(self.spawn_point_id, player) as f32);
        }

        player.set_move_direction(Direction::Left);
    }

    pub fn set_spawn_point_id(&mut self, val: i32) {
        self.spawn_point_id = val;
    }

    pub fn set_map_time(&mut self, time: i32) {
        self.map_time = time;
    }

    pub fn set_in_event(&mut self, val: bool) {
        self.in_event = val;
    }

    pub fn set_draw_lines(&mut self, val: bool) {
        self.draw_lines = val;
    }

    fn load_minions_lvl_1_1(&mut self, map_resource: &mut MapResource) {
        map_resource.clear_minions();
        self.add_goombas(704, 368, Direction::Left, map_resource);
        self.add_goombas(1280, 368, Direction::Left, map_resource);
        self.add_goombas(1632, 368, Direction::Left, map_resource);
        self.add_goombas(1680, 368, Direction::Left, map_resource);
        self.add_goombas(2560, 112, Direction::Left, map_resource);
        self.add_goombas(2624, 112, Direction::Left, map_resource);
        self.add_goombas(3104, 368, Direction::Left, map_resource);
        self.add_goombas(3152, 368, Direction::Left, map_resource);
        self.add_koppa(107 * 32, 368, 1, Direction::Left, map_resource);
        self.add_goombas(3648, 368, Direction::Left, map_resource);
        self.add_goombas(3696, 368, Direction::Left, map_resource);
        self.add_goombas(3968, 368, Direction::Left, map_resource);
        self.add_goombas(4016, 368, Direction::Left, map_resource);
        self.add_goombas(4096, 112, Direction::Left, map_resource);
        self.add_goombas(4144, 112, Direction::Left, map_resource);
        self.add_goombas(5568, 368, Direction::Left, map_resource);
        self.add_goombas(5612, 368, Direction::Left, map_resource);
    }

    fn load_pipe_events_lvl_1_1(&mut self) {
        self.pipe.push(Pipe::from(
            PipeState::Vertical,
            (57, 5),
            (58, 5),
            (242 * 32, 32),
            self.current_level_id,
            1,
            false,
            350,
            1,
            false,
        ));
        self.pipe.push(Pipe::from(
            PipeState::HorizontalToVertical,
            (253, 3),
            (253, 2),
            (163 * 32, GAME_HEIGHT as i32 - 16 - 3 * 32),
            self.current_level_id,
            0,
            true,
            350,
            1,
            false,
        ));
    }

    fn load_lvl_1_1(&mut self, map_resource: &mut MapResource, event: &mut Event) {
        self.clear_map(map_resource, event);

        self.map_width = 260;
        self.map_height = 25;
        self.level_type = 0;
        self.map_time = 400;

        self.create_map(map_resource);
        self.load_minions_lvl_1_1(map_resource);
        self.load_pipe_events_lvl_1_1();

        self.struct_bush(0, 2, 2);
        self.struct_bush(16, 2, 1);
        self.struct_bush(48, 2, 2);
        self.struct_bush(64, 2, 1);
        self.struct_bush(96, 2, 2);
        self.struct_bush(112, 2, 1);
        self.struct_bush(144, 2, 2);
        self.struct_bush(160, 2, 1);
        self.struct_bush(192, 2, 2);
        self.struct_bush(208, 2, 1);

        self.struct_cloud(8, 10, 1);
        self.struct_cloud(19, 11, 1);
        self.struct_cloud(27, 10, 3);
        self.struct_cloud(36, 11, 2);
        self.struct_cloud(56, 10, 1);
        self.struct_cloud(67, 11, 1);
        self.struct_cloud(75, 10, 3);
        self.struct_cloud(84, 11, 2);
        self.struct_cloud(104, 10, 1);
        self.struct_cloud(115, 11, 1);
        self.struct_cloud(123, 10, 3);
        self.struct_cloud(132, 11, 2);
        self.struct_cloud(152, 10, 1);
        self.struct_cloud(163, 11, 1);
        self.struct_cloud(171, 10, 3);
        self.struct_cloud(180, 11, 2);
        self.struct_cloud(200, 10, 1);
        self.struct_cloud(211, 11, 1);
        self.struct_cloud(219, 10, 3);

        self.struct_grass(11, 2, 3);
        self.struct_grass(23, 2, 1);
        self.struct_grass(41, 2, 2);
        self.struct_grass(59, 2, 3);
        self.struct_grass(71, 2, 1);
        self.struct_grass(89, 2, 2);
        self.struct_grass(107, 2, 3);
        self.struct_grass(119, 2, 1);
        self.struct_grass(137, 2, 2);
        self.struct_grass(157, 2, 1);
        self.struct_grass(167, 2, 1);
        self.struct_grass(205, 2, 1);
        self.struct_grass(215, 2, 1);

        self.struct_gnd(0, 0, 69, 2);
        self.struct_gnd(71, 0, 15, 2);
        self.struct_gnd(89, 0, 64, 2);
        self.struct_gnd(155, 0, 85, 2);

        self.struct_gnd2(134, 2, 4, Direction::Left);
        self.struct_gnd2(140, 2, 4, Direction::Right);
        self.struct_gnd2(148, 2, 4, Direction::Left);
        self.struct_gnd2_with_size(152, 2, 1, 4);
        self.struct_gnd2(155, 2, 4, Direction::Right);
        self.struct_gnd2(181, 2, 8, Direction::Left);
        self.struct_gnd2_with_size(189, 2, 1, 8);
        self.struct_gnd2_with_size(198, 2, 1, 1);

        self.struct_block_q(16, 5, 1);
        self.struct_brick(20, 5, 1, 1);
        self.struct_block_q(21, 5, 1);
        self.l_map[21][5].set_spawn_mushroom(true);
        self.struct_brick(22, 5, 1, 1);
        self.struct_block_q(22, 9, 1);
        self.struct_block_q(23, 5, 1);
        self.struct_brick(24, 5, 1, 1);

        self.struct_block_q2(64, 6, 1);
        self.l_map[64][6].set_spawn_mushroom(true);
        self.l_map[64][6].set_power_up(false);

        self.struct_brick(77, 5, 1, 1);
        self.struct_block_q(78, 5, 1);
        self.l_map[78][5].set_spawn_mushroom(true);
        self.struct_brick(79, 5, 1, 1);

        self.struct_brick(80, 9, 8, 1);
        self.struct_brick(91, 9, 3, 1);
        self.struct_block_q(94, 9, 1);
        self.struct_brick(94, 5, 1, 1);
        self.l_map[94][5].set_num_of_use(4);

        self.struct_brick(100, 5, 2, 1);

        self.struct_block_q(106, 5, 1);
        self.struct_block_q(109, 5, 1);
        self.struct_block_q(109, 9, 1);
        self.l_map[109][9].set_spawn_mushroom(true);
        self.struct_block_q(112, 5, 1);

        self.struct_brick(118, 5, 1, 1);

        self.struct_brick(121, 9, 3, 1);

        self.struct_brick(128, 9, 1, 1);
        self.struct_block_q(129, 9, 2);
        self.struct_brick(131, 9, 1, 1);

        self.struct_brick(129, 5, 2, 1);

        self.struct_brick(168, 5, 2, 1);
        self.struct_block_q(170, 5, 1);
        self.struct_brick(171, 5, 1, 1);

        self.l_map[101][5].set_spawn_star(true);

        self.struct_pipe(28, 2, 1);
        self.struct_pipe(38, 2, 2);
        self.struct_pipe(46, 2, 3);
        self.struct_pipe(57, 2, 3);
        self.struct_pipe(163, 2, 1);
        self.struct_pipe(179, 2, 1);

        self.struct_end(198, 3, 9, map_resource);
        self.struct_castle_small(202, 2);

        // ----- MAP 1_1_2 -----
        self.set_level_type(1);

        self.struct_gnd(240, 0, 17, 2);

        self.struct_brick(240, 2, 1, 11);
        self.struct_brick(244, 2, 7, 3);
        self.struct_brick(244, 12, 7, 1);

        self.struct_pipe_vertical(255, 2, 10);
        self.struct_pipe_horizontal(253, 2, 1);

        self.struct_coins(244, 5, 7, 1);
        self.struct_coins(244, 7, 7, 1);
        self.struct_coins(245, 9, 5, 1);

        // ----- END LEVEL
        self.set_level_type(0);
    }

    fn load_lvl_1_2(&mut self) {}

    fn load_lvl_1_3(&mut self) {}

    fn load_lvl_1_4(&mut self) {}

    fn load_lvl_2_1(&mut self) {}

    fn load_lvl_2_2(&mut self) {}

    fn load_lvl_2_3(&mut self) {}

    fn load_lvl_2_4(&mut self) {}

    fn load_lvl_3_1(&mut self) {}

    fn load_lvl_3_2(&mut self) {}

    fn load_lvl_3_3(&mut self) {}

    fn load_lvl_3_4(&mut self) {}

    fn load_lvl_4_1(&mut self) {}

    fn load_lvl_4_2(&mut self) {}

    fn load_lvl_4_3(&mut self) {}

    fn load_lvl_4_4(&mut self) {}

    fn load_lvl_5_1(&mut self) {}

    fn load_lvl_5_2(&mut self) {}

    fn load_lvl_5_3(&mut self) {}

    fn load_lvl_5_4(&mut self) {}

    fn load_lvl_6_1(&mut self) {}

    fn load_lvl_6_2(&mut self) {}

    fn load_lvl_6_3(&mut self) {}

    fn load_lvl_6_4(&mut self) {}

    fn load_lvl_7_1(&mut self) {}

    fn load_lvl_7_2(&mut self) {}

    fn load_lvl_7_3(&mut self) {}

    fn load_lvl_7_4(&mut self) {}

    fn load_lvl_8_1(&mut self) {}

    fn load_lvl_8_2(&mut self) {}

    fn load_lvl_8_3(&mut self) {}

    fn load_lvl_8_4(&mut self) {}

    pub fn load_lvl(&mut self, map_resource: &mut MapResource, event: &mut Event) {
        self.clear_pipe_events();
        match self.current_level_id {
            0 => self.load_lvl_1_1(map_resource, event),
            1 => self.load_lvl_1_2(),
            2 => self.load_lvl_1_3(),
            3 => self.load_lvl_1_4(),
            4 => self.load_lvl_2_1(),
            5 => self.load_lvl_2_2(),
            6 => self.load_lvl_2_3(),
            7 => self.load_lvl_2_4(),
            8 => self.load_lvl_3_1(),
            9 => self.load_lvl_3_2(),
            10 => self.load_lvl_3_3(),
            11 => self.load_lvl_3_4(),
            12 => self.load_lvl_4_1(),
            13 => self.load_lvl_4_2(),
            14 => self.load_lvl_4_3(),
            15 => self.load_lvl_4_4(),
            16 => self.load_lvl_5_1(),
            17 => self.load_lvl_5_1(),
            18 => self.load_lvl_5_3(),
            19 => self.load_lvl_5_4(),
            20 => self.load_lvl_6_1(),
            21 => self.load_lvl_6_2(),
            22 => self.load_lvl_6_3(),
            23 => self.load_lvl_6_4(),
            24 => self.load_lvl_7_1(),
            25 => self.load_lvl_7_2(),
            26 => self.load_lvl_7_3(),
            27 => self.load_lvl_7_4(),
            28 => self.load_lvl_8_1(),
            29 => self.load_lvl_8_2(),
            30 => self.load_lvl_8_3(),
            31 => self.load_lvl_8_4(),
            _ => {}
        };
    }

    pub fn reset_game_data(
        &mut self,
        player: &mut Player,
        map_resource: &mut MapResource,
        event: &mut Event,
    ) {
        self.current_level_id = 0;
        self.spawn_point_id = 0;
        player.set_coins(0);
        player.set_score(0);
        player.reset_power_lvl();
        player.set_nums_of_lives(1000);
        self.set_spawn_point(player);
        self.load_lvl(map_resource, event);
    }

    pub fn update_blocks(&mut self, time_system: &TimerSubsystem) {
        for id in [2, 8, 29, 55, 57, 70, 71, 72, 73, 82] {
            self.block[id].borrow_sprite_mut().update(time_system);
        }
    }

    pub fn update_minion_blocks(&mut self, time_system: &TimerSubsystem) {
        for i in [0, 4, 6, 7, 8, 10, 12, 14, 15, 30, 31] {
            self.v_minion[i as usize]
                .borrow_sprite_mut()
                .update(time_system);
        }

        for i in 17..25 {
            self.v_minion[i as usize]
                .borrow_sprite_mut()
                .update(time_system);
        }

        for i in 43..49 {
            self.v_minion[i as usize]
                .borrow_sprite_mut()
                .update(time_system);
        }

        for i in [51, 52, 53, 55, 57, 62] {
            self.v_minion[i as usize]
                .borrow_sprite_mut()
                .update(time_system);
        }
    }

    pub fn update_minions(
        &mut self,
        time_system: &TimerSubsystem,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        player: &mut Player,
        cfg: &mut CFG,
    ) {
        map_resource.update_minions(self, player, music_manager, cfg, time_system);
    }

    pub fn update_player(
        &mut self,
        player: &mut Player,
        time_system: &TimerSubsystem,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
        cfg: &mut CFG,
    ) {
        player.update(self, time_system, map_resource, music_manager, event, cfg);
        self.check_spawn_point(player);
    }

    pub fn update(
        &mut self,
        time_system: &TimerSubsystem,
        map_resource: &mut MapResource,
        event: &mut Event,
        music_manager: &mut MusicManager,
        player: &mut Player,
        cfg: &mut CFG,
        menu_manager: &mut MenuManager,
        menu_compositor: &mut MenuCompositor,
    ) {
        self.update_blocks(time_system);

        if !player.in_level_animation {
            self.update_minion_blocks(time_system);
            self.update_minions(time_system, map_resource, music_manager, player, cfg);

            if !self.in_event {
                self.update_player(player, time_system, map_resource, music_manager, event, cfg);
                self.frame_id += 1;

                if self.frame_id > 32 {
                    self.frame_id = 0;
                    if self.map_time > 0 {
                        self.map_time -= 1;
                        if self.map_time == 90 {
                            music_manager.stop_music();
                            music_manager.play_chunk(ChunkState::LOWTIME);
                        } else if self.map_time == 86 {
                            music_manager.change_music(self, event, true, true);
                        }

                        if self.map_time <= 0 {
                            self.player_death(true, true, player, music_manager, event);
                        }
                    }
                }
            } else {
                event.animation(
                    self,
                    player,
                    time_system,
                    music_manager,
                    menu_manager,
                    cfg,
                    menu_compositor,
                    map_resource,
                );
            }

            for platform in map_resource.platform.iter_mut() {
                platform.update();
            }
        } else {
            player.power_up_animation();
        }

        // 过滤出仍然存活的，并执行update
        map_resource.block_debris = map_resource
            .block_debris
            .extract_if(.., |block_debris| block_debris.debris_state.is_not_delete())
            .collect();
        for block_debris in map_resource.block_debris.iter_mut() {
            block_debris.update();
        }

        self.points = self
            .points
            .extract_if(.., |point| point.deleted == false)
            .collect();
        for point in self.points.iter_mut() {
            point.update();
        }

        let mut alive_coin: Vec<Coin> = map_resource
            .coin
            .extract_if(.., |coin| coin.delete == false)
            .collect();
        for dead_coin in map_resource.coin.iter() {
            self.points
                .push(Points::from(dead_coin.xy, "200".to_string()));
        }
        for coin in alive_coin.iter_mut() {
            coin.update();
        }
        map_resource.coin = alive_coin;
    }

    pub fn update_minions_collisions(
        &mut self,
        time_system: &TimerSubsystem,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        player: &mut Player,
        cfg: &mut CFG,
        event: &mut Event,
    ) {
        let end = map_resource.l_minion_list_size;
        for i in 0..end {
            let end = map_resource.l_minion[i as usize].len() as i32;
            for j in 0..end {
                let mut minion_ij = std::mem::replace(
                    &mut map_resource.l_minion[i as usize][j as usize],
                    Box::new(Minion::default()) as Box<dyn LikeMinion>,
                );
                if !minion_ij.collise_only_with_player() && minion_ij.get_dead_time() < 0 {
                    // compare minion_ij with minion_i_j+1 minion_i_j+2 ...
                    for k in (j + 1)..end {
                        let minion_ik = &mut map_resource.l_minion[i as usize][k as usize];
                        compare_minion(
                            minion_ik,
                            &mut minion_ij,
                            time_system,
                            player,
                            self,
                            music_manager,
                        );
                    }

                    // compare minion_ij with minion_i+1_0 minion_i+1_1 minion_i+1_2 ...
                    if i + 1 < map_resource.l_minion_list_size {
                        let end = map_resource.l_minion[(i + 1) as usize].len() as i32;
                        for k in 0..end {
                            let minion_iplus1_k =
                                &mut map_resource.l_minion[(i + 1) as usize][k as usize];
                            compare_minion(
                                minion_iplus1_k,
                                &mut minion_ij,
                                time_system,
                                player,
                                self,
                                music_manager,
                            );
                        }
                    }
                }
                map_resource.l_minion[i as usize][j as usize] = minion_ij;
            }
        }

        if self.in_event || player.in_level_animation {
            return;
        }

        // check collisions with player
        let player_x = player.x - self.x;
        let player_x_end = player_x + player.hit_box_x() as f32;
        let player_y = player.y;
        let player_y_end = player.y + player.hit_box_y() as f32;

        let val = (-self.x + player.x) as i32;
        let list_id = self.get_list_id(val);
        let val = list_id - if list_id > 0 { 1 } else { 0 };

        let l_minion_size_vec: Vec<i32> = map_resource
            .l_minion
            .iter()
            .map(|v| v.len() as i32)
            .collect();

        for i in val..(val + 2) {
            let end = l_minion_size_vec[i as usize];
            for j in 0..end {
                let mut minion_ij = std::mem::replace(
                    &mut map_resource.l_minion[i as usize][j as usize],
                    Box::new(Minion::default()),
                );
                let (minion_ij_x, minion_ij_y) = minion_ij.get_xy();
                let minion_ij_hit_box_x = minion_ij.get_hit_box().0 as f32;
                let minion_ij_hit_box_y = minion_ij.get_hit_box().1 as f32;
                let minion_ij_x_end = minion_ij_x + minion_ij_hit_box_x;
                let minion_ij_y_end = minion_ij_y + minion_ij_hit_box_y;

                if minion_ij.get_dead_time() >= 0 {
                    map_resource.l_minion[i as usize][j as usize] = minion_ij;
                    continue;
                }

                if player_x >= minion_ij_x && player_x <= minion_ij_x_end
                    || player_x_end >= minion_ij_x && player_x_end <= minion_ij_x_end
                {
                    if minion_ij_y - 2f32 <= player_y_end && minion_ij_y + 16f32 >= player_y_end {
                        minion_ij.collision_with_player(
                            true,
                            self,
                            player,
                            time_system,
                            music_manager,
                            cfg,
                            map_resource,
                            event,
                        );
                    } else if minion_ij_y <= player_y_end && minion_ij_y_end >= player_y_end
                        || minion_ij_y <= player_y && minion_ij_y_end >= player_y_end
                    {
                        minion_ij.collision_with_player(
                            false,
                            self,
                            player,
                            time_system,
                            music_manager,
                            cfg,
                            map_resource,
                            event,
                        );
                    }
                }

                map_resource.l_minion[i as usize][j as usize] = minion_ij;
            }
        }
    }

    pub fn check_spawn_point(&mut self, player: &mut Player) {
        let val = self.get_num_of_spawn_points();
        if val <= 1 {
            return;
        }

        let mut i = self.spawn_point_id + 1;
        while i < val {
            let v = self.get_spawn_point_x(i);
            if v > (player.x - self.x) as i32 && v < (player.x - self.x) as i32 + 128 {
                self.spawn_point_id = i;
            }
            i += 1;
        }
    }

    pub fn check_collision(&self, xy: (i32, i32), check_visible: bool) -> bool {
        let block_id = self.l_map[xy.0 as usize][xy.1 as usize].block_id;
        let ref block = self.block[block_id as usize];
        let out = block.collision && (if check_visible { block.visible } else { true });
        out
    }

    pub fn check_collision_on_top_of_the_block(
        &mut self,
        x: i32,
        y: i32,
        player: &mut Player,
        music_manager: &mut MusicManager,
        map_resource: &mut MapResource,
        time_system: &TimerSubsystem,
    ) {
        let l_map_x_y_plus = &mut self.l_map[x as usize][(y + 1) as usize];
        let block_id = l_map_x_y_plus.block_id;
        match block_id {
            29 | 71 | 72 | 73 => {
                l_map_x_y_plus.set_block_id(0);
                map_resource
                    .coin
                    .push(Coin::from((x * 32 + 7, GAME_HEIGHT as i32 - y * 32 - 48)));
                music_manager.play_chunk(ChunkState::COIN);
                player.set_coins((player.coins + 1) as i32);
                return;
            }
            _ => {}
        };

        let start = (x - x % 5) / 5;
        let end = start + 3;
        let end = end.min(map_resource.l_minion_list_size);
        for i in start..end {
            let tail = map_resource.l_minion[i as usize].len();
            for j in 0..tail {
                let l_minion_i_j = &mut map_resource.l_minion[i as usize][j];
                let check_x_min = l_minion_i_j.get_xy().0 as i32 >= x * 32;
                let check_x_max = l_minion_i_j.get_xy().0 as i32 <= x * 32 + 32;
                let check_x_end_min =
                    l_minion_i_j.get_xy().0 as i32 + l_minion_i_j.get_hit_box().0 >= x * 32;
                let check_x_end_max =
                    l_minion_i_j.get_xy().0 as i32 + l_minion_i_j.get_hit_box().0 <= x * 32 + 32;
                let result = check_x_min && check_x_max || check_x_end_min && check_x_end_max;
                if !l_minion_i_j.collise_only_with_player()
                    && l_minion_i_j.get_minion_state() >= 0
                    && result
                {
                    let check_y_end_min = l_minion_i_j.get_xy().1 as i32
                        + l_minion_i_j.get_hit_box().1
                        >= GAME_HEIGHT as i32 - 24 - y * 32;
                    let check_y_end_max = l_minion_i_j.get_xy().1 as i32
                        + l_minion_i_j.get_hit_box().1
                        <= GAME_HEIGHT as i32 - y * 32 + 16;
                    if check_y_end_min && check_y_end_max {
                        l_minion_i_j.set_move_direction(
                            if l_minion_i_j.get_move_direction().is_left() {
                                Direction::Right
                            } else {
                                Direction::Left
                            },
                        );
                        l_minion_i_j.set_minion_state(-2, time_system, player, self, music_manager);
                    }
                }
            }
        }
    }

    pub fn check_collision_lb(&self, x: i32, y: i32, hit_box_y: i32, check_visible: bool) -> bool {
        let pos = self.get_block_id(x, y + hit_box_y);
        self.check_collision(pos, check_visible)
    }

    pub fn check_collision_lt(&self, x: i32, y: i32, check_visible: bool) -> bool {
        let pos = self.get_block_id(x, y);
        self.check_collision(pos, check_visible)
    }

    pub fn check_collision_lc(&self, x: i32, y: i32, hit_box_y: i32, check_visible: bool) -> bool {
        let pos = self.get_block_id(x, y + hit_box_y);
        self.check_collision(pos, check_visible)
    }

    pub fn check_collision_rc(
        &self,
        x: i32,
        y: i32,
        hit_box_x: i32,
        hit_box_y: i32,
        check_visible: bool,
    ) -> bool {
        let pos = self.get_block_id(x + hit_box_x, y + hit_box_y);
        self.check_collision(pos, check_visible)
    }

    pub fn check_collision_rb(
        &self,
        x: i32,
        y: i32,
        hit_box_x: i32,
        hit_box_y: i32,
        check_visible: bool,
    ) -> bool {
        let pos = self.get_block_id(x + hit_box_x, y + hit_box_y);
        self.check_collision(pos, check_visible)
    }

    pub fn check_collision_rt(&self, x: i32, y: i32, hit_box_x: i32, check_visible: bool) -> bool {
        let pos = self.get_block_id(x + hit_box_x, y);
        self.check_collision(pos, check_visible)
    }

    /// 检测处于(x,y)的hitbox是否和地图中的platform发生碰撞，
    /// (x,y)是相对于窗口的坐标。窗口左上角是原点，向右是x轴正方向，
    /// 向下是y轴正方向
    pub fn check_collision_with_platform(
        &self,
        x: i32,
        y: i32,
        hit_box_width: i32,
        hit_box_height: i32,
        map_resource: &mut MapResource,
    ) -> i32 {
        // platform 的 x 坐标是相对于map而言的，在和platform比较
        // 之前，需要先转为相对于map的x坐标
        let hit_box_x_relative_to_map = x as f32 - self.x;

        for (i, platform) in map_resource.platform.iter().enumerate() {
            // hitbox的左边界不超过platform的右边界
            let hit_box_left_side_before_platform_right_side =
                hit_box_x_relative_to_map <= platform.xy.0 + (platform.size * 16) as f32;
            // hitbox的右边界超过platform的左边界
            let hit_box_right_side_after_platform_left_side =
                hit_box_x_relative_to_map + hit_box_width as f32 >= platform.xy.0;
            // 同时满足这两点，hitbox就和platform在x轴重叠碰撞
            if hit_box_left_side_before_platform_right_side
                && hit_box_right_side_after_platform_left_side
            {
                let hitbox_bottom = (y + hit_box_height) as f32;
                // y 轴方向也和platform存在重叠
                // notice: 16f32应该是platform高度的硬编码，第一版代码和cpp源代码看齐，暂不做优化
                if hitbox_bottom >= platform.xy.1 && hitbox_bottom <= platform.xy.1 + 16f32 {
                    return i as i32;
                }
            }
        }

        -1
    }

    pub fn get_map_block(&self, x: i32, y: i32) -> &MapLevel {
        &self.l_map[x as usize][y as usize]
    }

    pub fn get_map_block_mut(&mut self, x: i32, y: i32) -> &mut MapLevel {
        &mut self.l_map[x as usize][y as usize]
    }

    pub fn get_minion_block(&self, block_id: i32) -> &Block<'a> {
        &self.v_minion[block_id as usize]
    }

    pub fn get_minion_block_mut(&mut self, block_id: i32) -> &mut Block<'a> {
        &mut self.v_minion[block_id as usize]
    }

    pub fn player_death(
        &mut self,
        animation: bool,
        instant_death: bool,
        player: &mut Player,
        music_manager: &mut MusicManager,
        event: &mut Event,
    ) {
        if player.power_lvl == 0 && !player.unkillable || instant_death {
            self.in_event = true;
            event.reset_data();
            event.set_delay(150);
            event.set_new_current_level(self.current_level_id);
            event.set_new_move_map(self.move_map);
            event.set_event_type_id(EventType::Normal);
            event.set_speed(4);
            event.set_new_level_type(self.level_type);
            player.reset_jump();
            player.stop_move();
            player.reset_power_lvl();

            if animation {
                player.set_y(player.y + 4f32);
                event.old_dir.push(AnimationType::DEATHNOTHING);
                event.old_length.push(30);
                event.old_dir.push(AnimationType::DEATHTOP);
                event.old_length.push(64);
                event.old_dir.push(AnimationType::DEATHBOT);
                event
                    .old_length
                    .push(GAME_HEIGHT as i32 - player.y as i32 + 128);
            } else {
                event.old_dir.push(AnimationType::DEATHTOP);
                event.old_length.push(1);
            }

            event.old_dir.push(AnimationType::NOTHING);
            event.old_length.push(64);

            if player.life > 1 {
                event.old_dir.push(AnimationType::LOADINGMENU);
                event.old_length.push(90);
            } else {
                event.old_dir.push(AnimationType::GAMEOVER);
                event.old_length.push(90);
            }
            player.set_nums_of_lives(player.life - 1);
            music_manager.stop_music();
            music_manager.play_chunk(ChunkState::DEATH);
            return;
        }

        if !player.unkillable {
            player.set_power_lvl(player.power_lvl - 1, music_manager, self);
        }
    }

    fn spawn_vine(
        &mut self,
        music_manager: &mut MusicManager,
        map_resource: &mut MapResource,
        x: i32,
        y: i32,
    ) {
        self.add_vine(
            x,
            y,
            0,
            if self.level_type == 0 || self.level_type == 4 {
                34
            } else {
                36
            },
            music_manager,
            map_resource,
        );
    }

    fn pipe_use(&mut self, player: &Player) {
        let end = self.pipe.len() as i32;
        for i in 0..end {
            let pipe = std::mem::replace(&mut self.pipe[i as usize], Pipe::default());
            pipe.check_use(self, player);
            self.pipe[i as usize] = pipe;
        }
    }

    /// 处理超级马里奥最终升旗
    fn end_use(
        &mut self,
        event: &mut Event,
        player: &mut Player,
        music_manager: &mut MusicManager,
        map_resource: &mut MapResource,
    ) {
        self.in_event = true;
        event.reset_data();
        player.reset_jump();
        player.stop_move();
        event.set_new_underwater(false);
        music_manager.stop_music();
        music_manager.play_chunk(ChunkState::LEVELEND);
        event.set_event_type_id(EventType::End);

        let game_height = GAME_HEIGHT as i32;
        let threshold_lowest = game_height - 16 - 10 * 32;
        let threshold_second = game_height - 16 - 8 * 32;
        let threshold_third = game_height - 16 - 6 * 32;
        let threshold_fourth = game_height - 16 - 4 * 32;
        let player_y_pos = player.y as i32;

        // 根据超级马里奥摸到的旗子高度，决定它得到了多少分数
        map_resource.flag.as_mut().and_then(|f| {
            let val = if player_y_pos < threshold_lowest {
                5000
            } else if player_y_pos < threshold_second {
                2000
            } else if player_y_pos < threshold_third {
                500
            } else if player_y_pos < threshold_fourth {
                200
            } else {
                100
            };
            f.set_points(val);
            Some(())
        });

        event.old_dir.push(AnimationType::RIGHTEND);
        event.old_length.push(player.hit_box_x());

        event.old_dir.push(AnimationType::ENDBOT1);
        event
            .old_length
            .push(game_height - 16 - 32 * 2 - player.y as i32 - player.hit_box_y() - 2);

        event.old_dir.push(AnimationType::ENDBOT2);
        event
            .old_length
            .push(game_height - 16 - 32 * 2 - player.y as i32 - player.hit_box_y() - 2);

        event.old_dir.push(AnimationType::RIGHTEND);
        event.old_length.push(player.hit_box_x());

        event.old_dir.push(AnimationType::BOTRIGHTEND);
        event.old_length.push(32);

        event.old_dir.push(AnimationType::RIGHTEND);
        event.old_length.push(132);
        event.set_speed(3);

        match self.current_level_id {
            0 => {
                event.set_new_level_type(100);
                event.set_delay(1500);
                event.set_new_current_level(1);
                event.set_in_event(true);
                event.set_new_map_x(-210 * 32);
                event.set_new_player_xy((64, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(false);

                player.set_move_direction(Direction::Left);

                event.redraw_xy.push((204, 2));
                event.redraw_xy.push((204, 3));
                event.redraw_xy.push((205, 2));
                event.redraw_xy.push((205, 3));
            }
            1 => {
                event.set_new_level_type(0);
                event.set_delay(1500);
                event.set_new_current_level(2);
                event.set_in_event(false);

                event.set_new_map_x(0);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);

                player.set_move_direction(Direction::Left);

                event.redraw_xy.push((309, 2));
                event.redraw_xy.push((309, 3));
                event.redraw_xy.push((310, 2));
                event.redraw_xy.push((310, 3));
            }
            2 => {
                event.set_new_level_type(3);
                event.set_delay(1500);
                event.set_new_current_level(3);
                event.set_in_event(false);
                event.set_new_player_xy((84, 150));
                event.set_new_move_map(true);
                event.set_new_map_x(0);

                player.set_move_direction(Direction::Left);

                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(32);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(32);
                    Some(())
                });

                event.redraw_xy.push((159, 2));
                event.redraw_xy.push((159, 3));
                event.redraw_xy.push((160, 2));
                event.redraw_xy.push((160, 3));
            }
            4 => {
                event.set_new_level_type(100);
                event.set_delay(1500);
                event.set_new_current_level(5);
                event.set_in_event(true);
                event.set_new_map_x(-220 * 32);
                event.set_new_player_xy((64, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(false);

                player.set_move_direction(Direction::Left);

                event.redraw_xy.push((206, 2));
                event.redraw_xy.push((206, 3));
                event.redraw_xy.push((207, 2));
                event.redraw_xy.push((207, 3));
            }
            5 => {
                event.set_new_level_type(0);
                event.set_delay(1500);
                event.set_new_current_level(6);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);

                player.set_move_direction(Direction::Left);

                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(32);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(32);
                    Some(())
                });

                event.redraw_xy.push((299, 2));
                event.redraw_xy.push((299, 3));
                event.redraw_xy.push((300, 2));
                event.redraw_xy.push((300, 3));
            }
            6 => {
                event.set_new_level_type(3);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);
                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(32);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(32);
                    Some(())
                });

                event.redraw_xy.push((232, 2));
                event.redraw_xy.push((232, 3));
                event.redraw_xy.push((234, 2));
                event.redraw_xy.push((234, 3));
            }
            8 => {
                event.set_new_level_type(4);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);
                event.redraw_xy.push((206, 2));
                event.redraw_xy.push((206, 3));
                event.redraw_xy.push((207, 2));
                event.redraw_xy.push((207, 3));
            }
            9 => {
                event.set_new_level_type(4);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);
                event.redraw_xy.push((215, 2));
                event.redraw_xy.push((215, 3));
                event.redraw_xy.push((216, 2));
                event.redraw_xy.push((216, 3));
            }
            10 => {
                event.set_new_level_type(3);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, 150));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);
                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(32);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(32);
                    Some(())
                });

                event.redraw_xy.push((158, 2));
                event.redraw_xy.push((158, 3));
                event.redraw_xy.push((159, 2));
                event.redraw_xy.push((159, 3));
            }
            12 => {
                event.set_new_level_type(100);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(true);
                event.set_new_map_x(-240 * 32);
                event.set_new_player_xy((64, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(false);
                player.set_move_direction(Direction::Left);

                event.redraw_xy.push((231, 2));
                event.redraw_xy.push((231, 3));
                event.redraw_xy.push((232, 2));
                event.redraw_xy.push((232, 3));
            }
            13 => {
                event.set_new_level_type(0);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.redraw_xy.push((419, 2));
                event.redraw_xy.push((419, 3));
                event.redraw_xy.push((420, 2));
                event.redraw_xy.push((420, 3));
            }
            14 => {
                event.set_new_level_type(3);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, 150));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(32);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(32);
                    Some(())
                });

                event.redraw_xy.push((154, 2));
                event.redraw_xy.push((154, 3));
                event.redraw_xy.push((155, 2));
                event.redraw_xy.push((155, 3));
            }

            16 => {
                event.set_new_level_type(0);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(-80 * 32);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.redraw_xy.push((205, 2));
                event.redraw_xy.push((205, 3));
                event.redraw_xy.push((206, 2));
                event.redraw_xy.push((206, 3));
            }

            17 => {
                event.set_new_level_type(0);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.redraw_xy.push((286, 2));
                event.redraw_xy.push((286, 3));
                event.redraw_xy.push((287, 2));
                event.redraw_xy.push((287, 3));
            }
            18 => {
                event.set_new_level_type(3);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, 150));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(32);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(32);
                    Some(())
                });

                event.redraw_xy.push((159, 2));
                event.redraw_xy.push((159, 3));
                event.redraw_xy.push((160, 2));
                event.redraw_xy.push((160, 3));
            }
            20 => {
                event.set_new_level_type(4);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(-85 * 32);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(96);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(96);
                    Some(())
                });

                event.redraw_xy.push((194, 2));
                event.redraw_xy.push((194, 3));
                event.redraw_xy.push((195, 2));
                event.redraw_xy.push((195, 3));
            }
            21 => {
                event.set_new_level_type(4);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(32);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(32);
                    Some(())
                });

                event.redraw_xy.push((307, 2));
                event.redraw_xy.push((307, 3));
                event.redraw_xy.push((308, 2));
                event.redraw_xy.push((308, 3));
            }
            22 => {
                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(32);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(32);
                    Some(())
                });

                event.set_new_level_type(3);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, 150));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.redraw_xy.push((174, 2));
                event.redraw_xy.push((174, 3));
                event.redraw_xy.push((175, 2));
                event.redraw_xy.push((175, 3));
            }
            24 => {
                event.set_new_level_type(100);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(true);
                event.set_new_map_x(-220 * 32);
                event.set_new_player_xy((64, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(false);
                player.set_move_direction(Direction::Left);

                event.redraw_xy.push((185, 2));
                event.redraw_xy.push((185, 3));
                event.redraw_xy.push((186, 2));
                event.redraw_xy.push((186, 3));
            }
            25 => {
                event.set_new_level_type(0);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(32);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(32);
                    Some(())
                });

                event.redraw_xy.push((299, 2));
                event.redraw_xy.push((299, 3));
                event.redraw_xy.push((300, 2));
                event.redraw_xy.push((300, 3));
            }
            26 => {
                event.set_new_level_type(3);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, 150));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(32);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(32);
                    Some(())
                });

                event.redraw_xy.push((232, 2));
                event.redraw_xy.push((232, 3));
                event.redraw_xy.push((233, 2));
                event.redraw_xy.push((233, 3));
            }
            28 => {
                event.set_new_level_type(0);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(-80 * 32);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.redraw_xy.push((382, 2));
                event.redraw_xy.push((382, 3));
                event.redraw_xy.push((383, 2));
                event.redraw_xy.push((383, 3));
            }
            29 => {
                event.set_new_level_type(0);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, game_height - 48 - player.hit_box_y()));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.redraw_xy.push((222, 2));
                event.redraw_xy.push((222, 3));
                event.redraw_xy.push((223, 2));
                event.redraw_xy.push((223, 3));
            }
            30 => {
                event.set_new_level_type(3);
                event.set_delay(1500);
                event.set_new_current_level(event.new_current_level + 1);
                event.set_in_event(false);
                event.set_new_map_x(0);
                event.set_new_player_xy((84, 150));
                event.set_new_move_map(true);
                player.set_move_direction(Direction::Left);

                event.old_dir.push(AnimationType::RIGHT);
                event.old_length.push(128);

                map_resource.flag.as_mut().and_then(|f| {
                    f.set_castle_flag_extra_x(128);
                    Some(())
                });

                event.redraw_xy.push((224, 2));
                event.redraw_xy.push((224, 3));
                event.redraw_xy.push((225, 2));
                event.redraw_xy.push((225, 3));
            }
            _ => {}
        };

        event.old_dir.push(AnimationType::ENDPOINTS);
        event.old_length.push(self.map_time);

        event.old_dir.push(AnimationType::NOTHING);
        event.old_length.push(128);
    }

    fn end_boss(
        &mut self,
        event: &mut Event,
        player: &mut Player,
        music_manager: &mut MusicManager,
    ) {
        self.set_in_event(true);
        event.reset_data();
        player.reset_jump();
        player.stop_move();

        event.set_end_game(false);

        match self.current_level_id {
            31 => {
                event.set_end_game(true);
            }
            _ => {
                music_manager.stop_music();
                music_manager.play_chunk(ChunkState::CASTLEEND);
            }
        };

        let game_height = GAME_HEIGHT as i32;

        event.set_event_type_id(EventType::BossEnd);
        event.set_speed(3);
        event.set_new_level_type(0);
        event.set_new_current_level(event.new_current_level + 1);
        event.set_new_move_map(true);
        event.set_delay(500);
        event.set_in_event(false);
        event.set_new_map_x(0);
        event.set_new_player_xy((64, game_height - 48 - player.hit_box_y()));

        match self.current_level_id {
            7 | 19 => {
                event.set_new_level_type(4);
            }
            _ => {}
        };

        let val = GAME_HEIGHT as i32 - 16 - 5 * 32 - player.y as i32 + player.hit_box_y();
        let id = self.get_block_id_x(player.x as i32 + player.hit_box_x() / 2 - self.x as i32);
        let block_id = self.l_map[id as usize][6].block_id;
        let add_one = if block_id == 82 {
            event.old_dir.push(AnimationType::BOT);
            event.old_length.push(val);
            false
        } else {
            event.old_dir.push(AnimationType::BOTRIGHTEND);
            event.old_length.push(val);
            event.old_dir.push(AnimationType::RIGHT);
            event.old_length.push(val);
            true
        };

        event.old_dir.push(AnimationType::BOSSEND1);
        event.old_length.push(1);
        event.old_dir.push(AnimationType::NOTHING);
        event.old_length.push(10);

        event.old_dir.push(AnimationType::BOSSEND2);
        event.old_length.push(1);
        event.old_dir.push(AnimationType::NOTHING);
        event.old_length.push(3);

        for i in 0..6 {
            event.old_dir.push(AnimationType::BOSSEND3);
            event.old_length.push(2 + i);
            event.old_dir.push(AnimationType::NOTHING);
            event.old_length.push(3);
        }
        event.old_dir.push(AnimationType::BOSSEND4);
        event.old_length.push(1);

        for i in 6..12 {
            event.old_dir.push(AnimationType::BOSSEND3);
            event.old_length.push(2 + i);
            event.old_dir.push(AnimationType::NOTHING);
            event.old_length.push(3);
        }
        event.old_dir.push(AnimationType::NOTHING);
        event.old_length.push(90);

        if self.current_level_id == 31 {
            music_manager.stop_music();
            music_manager.play_chunk(ChunkState::PRINCESSMUSIC);
        }

        event.old_dir.push(AnimationType::BOTRIGHTBOSS);
        event.old_length.push(8 * 32);

        let val = self.get_block_id_x(
            (player.x as i32 + player.hit_box_x() / 2 - self.x as i32) * 32
                + 7 * 32
                + if add_one { 32 } else { 0 },
        );
        match self.current_level_id {
            31 => {
                event.old_dir.push(AnimationType::ENDGAMEBOSSTEXT1);
                event.old_length.push(val);
            }
            _ => {
                event.old_dir.push(AnimationType::BOSSTEXT1);
                event.old_length.push(val);
            }
        };

        event.old_dir.push(AnimationType::RIGHT);
        event.old_length.push(2 * 32 + 16);

        event.old_dir.push(AnimationType::MARIOSPRITE1);
        event.old_length.push(1);

        event.old_dir.push(AnimationType::NOTHING);
        event.old_length.push(90);

        let val = self.get_block_id_x(
            (player.x as i32 + player.hit_box_x() / 2 - self.x as i32) * 32
                + 5 * 32
                + 28
                + if add_one { 32 } else { 0 },
        );
        match self.current_level_id {
            31 => {
                event.old_dir.push(AnimationType::ENDGAMEBOSSTEXT2);
                event.old_length.push(val);
            }
            _ => {
                event.old_dir.push(AnimationType::BOSSTEXT2);
                event.old_length.push(val);
            }
        };

        event.old_dir.push(AnimationType::NOTHING);
        event
            .old_length
            .push(300 + (if self.current_level_id == 31 { 100 } else { 0 }));

        match self.current_level_id {
            31 => {
                event.old_dir.push(AnimationType::NOTHING);
                event.old_length.push(90);
            }
            _ => {}
        };
    }

    fn tp_use(&mut self) {
        match self.current_level_id {
            27 => {
                if self.btp {
                    if !(-self.x as i32 > 90 * 32) {
                        self.x -= (64 * 32) as f32;
                        self.btp = false;
                    }
                } else {
                    if !((-self.x as i32) < 90 * 32) {
                        self.x += (64 * 32) as f32;
                    }
                }
            }
            31 => {
                self.x += (75 * 32) as f32;
            }
            _ => {}
        };
    }

    fn tp_use2(&mut self) {
        match self.current_level_id {
            27 => {
                self.x += (64 * 32) as f32;
                self.btp = false;
            }
            31 => {
                self.x += (12 * 32) as f32;
            }
            _ => {}
        };
    }

    fn tp_use3(&mut self) {
        match self.current_level_id {
            27 => {
                self.btp = true;
            }
            31 => {
                self.x += (79 * 32) as f32;
            }
            _ => {}
        };
    }

    fn end_bonus(&mut self, event: &mut Event, player: &mut Player) {
        self.set_in_event(true);

        event.reset_data();
        player.reset_jump();
        player.stop_move();

        event.set_event_type_id(EventType::Normal);
        event.set_speed(3);

        event.set_new_level_type(self.level_type);
        event.set_new_current_level(self.current_level_id);
        event.set_new_move_map(true);

        event.set_delay(0);
        event.set_in_event(false);
        event.set_new_move_map(true);

        match self.current_level_id {
            4 => {
                event.set_new_map_x(-158 * 32 + 16);
                event.set_new_player_xy((128, -player.hit_box_y()));
            }
            8 => {
                event.set_new_map_x(-158 * 32 + 16);

                event.set_new_player_xy((128, -player.hit_box_y()));
            }
            17 => {
                event.set_new_map_x(-207 * 32 + 16);
                event.set_new_player_xy((128, -player.hit_box_y()));
            }
            21 => {
                event.set_new_map_x(-243 * 32 + 16);
                event.set_new_player_xy((128, -player.hit_box_y()));
            }
            _ => {}
        };

        event.old_dir.push(AnimationType::NOTHING);
        event.old_length.push(1);
    }

    fn do_block_8_or_55_job(
        &mut self,
        l_map_x_y: &mut MapLevel,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        player: &mut Player,
        time_system: &TimerSubsystem,
        minion_id: i32,
        x: i32,
        y: i32,
    ) {
        'condition: {
            if l_map_x_y.spawn_mushroom {
                if l_map_x_y.power_up {
                    if player.power_lvl == 0 {
                        map_resource.l_minion[minion_id as usize].push(
                            MushRoom::from(
                                (32 * x, GAME_HEIGHT as i32 - 16 - 32 * y),
                                true,
                                (x, y),
                                self,
                            )
                            .into(),
                        );
                        music_manager.play_chunk(ChunkState::MUSHROOMAPPER);
                        break 'condition;
                    }
                    map_resource.l_minion[minion_id as usize].push(
                        Flower::from((32 * x, GAME_HEIGHT as i32 - 16 - 32 * y), (x, y)).into(),
                    );
                    music_manager.play_chunk(ChunkState::MUSHROOMAPPER);
                    break 'condition;
                }

                map_resource.l_minion[minion_id as usize].push(
                    MushRoom::from(
                        (32 * x, GAME_HEIGHT as i32 - 16 - 32 * y),
                        false,
                        (x, y),
                        self,
                    )
                    .into(),
                );
                music_manager.play_chunk(ChunkState::MUSHROOMAPPER);
                break 'condition;
            }
            map_resource
                .coin
                .push(Coin::from((x * 32 + 7, GAME_HEIGHT as i32 - y * 32 - 48)));
            player.set_score(player.score + 200);
            music_manager.play_chunk(ChunkState::COIN);
            player.set_coins(player.coins as i32 + 1);
        }

        if l_map_x_y.num_of_use > 1 {
            l_map_x_y.set_num_of_use(l_map_x_y.num_of_use - 1);
        } else {
            l_map_x_y.set_num_of_use(0);
            let block_id = match self.level_type {
                0 | 4 => 9,
                _ => 56,
            };
            l_map_x_y.set_block_id(block_id);
        }
        l_map_x_y.start_block_animation();
        self.check_collision_on_top_of_the_block(
            x,
            y,
            player,
            music_manager,
            map_resource,
            time_system,
        );
    }

    fn do_block_13_28_81_work(
        &mut self,
        l_map_x_y: &mut MapLevel,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        player: &mut Player,
        time_system: &TimerSubsystem,
        minion_id: i32,
        x: i32,
        y: i32,
    ) {
        let block_id = match self.level_type {
            0 | 4 => 9,
            1 => 56,
            _ => 80,
        };

        if l_map_x_y.spawn_star {
            l_map_x_y.set_block_id(block_id);
            map_resource.l_minion[minion_id as usize]
                .push(Star::from((32 * x, GAME_HEIGHT as i32 - 16 - 32 * y), (x, y)).into());
            l_map_x_y.start_block_animation();
            music_manager.play_chunk(ChunkState::MUSHROOMAPPER);
            self.check_collision_on_top_of_the_block(
                x,
                y,
                player,
                music_manager,
                map_resource,
                time_system,
            );
            return;
        }

        if l_map_x_y.spawn_mushroom {
            l_map_x_y.set_block_id(block_id);

            if l_map_x_y.power_up && player.power_lvl == 0 {
                map_resource.l_minion[minion_id as usize].push(
                    MushRoom::from(
                        (32 * x, GAME_HEIGHT as i32 - 16 - 32 * y),
                        true,
                        (x, y),
                        self,
                    )
                    .into(),
                );
            }

            if l_map_x_y.power_up && player.power_lvl != 0 {
                map_resource.l_minion[minion_id as usize]
                    .push(Flower::from((32 * x, GAME_HEIGHT as i32 - 16 - 32 * y), (x, y)).into());
            }

            if l_map_x_y.power_up == false {
                map_resource.l_minion[minion_id as usize].push(
                    MushRoom::from(
                        (32 * x, GAME_HEIGHT as i32 - 16 - 32 * y),
                        false,
                        (x, y),
                        self,
                    )
                    .into(),
                );
            }

            l_map_x_y.start_block_animation();
            music_manager.play_chunk(ChunkState::MUSHROOMAPPER);
            self.check_collision_on_top_of_the_block(
                x,
                y,
                player,
                music_manager,
                map_resource,
                time_system,
            );
            return;
        }

        if l_map_x_y.num_of_use > 0 {
            map_resource
                .coin
                .push(Coin::from((x * 32 + 7, GAME_HEIGHT as i32 - y * 32 - 48)));
            player.set_score(player.score + 200);
            player.set_coins(player.coins as i32 + 1);
            l_map_x_y.set_num_of_use(l_map_x_y.num_of_use - 1);
            if l_map_x_y.num_of_use == 0 {
                l_map_x_y.set_block_id(block_id);
            }
            music_manager.play_chunk(ChunkState::COIN);
            l_map_x_y.start_block_animation();
            self.check_collision_on_top_of_the_block(
                x,
                y,
                player,
                music_manager,
                map_resource,
                time_system,
            );
            return;
        }

        if player.power_lvl > 0 {
            l_map_x_y.set_block_id(0);
            map_resource
                .block_debris
                .push(BlockDebris::from(x * 32, GAME_HEIGHT as i32 - 48 - y * 32));
            music_manager.play_chunk(ChunkState::BLOCKBREAK);
        } else {
            l_map_x_y.start_block_animation();
            music_manager.play_chunk(ChunkState::BLOCKHIT);
        }
        self.check_collision_on_top_of_the_block(
            x,
            y,
            player,
            music_manager,
            map_resource,
            time_system,
        );
    }

    fn do_block_24_job(
        &mut self,
        l_map_x_y: &mut MapLevel,
        player: &mut Player,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        time_system: &TimerSubsystem,
        minion_id: i32,
        x: i32,
        y: i32,
    ) {
        if l_map_x_y.spawn_mushroom {
            if l_map_x_y.power_up && player.power_lvl == 0 {
                map_resource.l_minion[minion_id as usize].push(
                    MushRoom::from(
                        (32 * x, GAME_HEIGHT as i32 - 16 - 32 * y),
                        true,
                        (x, y),
                        self,
                    )
                    .into(),
                );
            }

            if l_map_x_y.power_up && player.power_lvl != 0 {
                map_resource.l_minion[minion_id as usize]
                    .push(Flower::from((32 * x, GAME_HEIGHT as i32 - 16 - 32 * y), (x, y)).into());
            }

            if l_map_x_y.power_up == false {
                map_resource.l_minion[minion_id as usize].push(
                    MushRoom::from(
                        (32 * x, GAME_HEIGHT as i32 - 16 - 32 * y),
                        false,
                        (x, y),
                        self,
                    )
                    .into(),
                );
            }

            music_manager.play_chunk(ChunkState::MUSHROOMAPPER);
        }

        if l_map_x_y.spawn_mushroom == false {
            map_resource
                .coin
                .push(Coin::from((x * 32 + 7, GAME_HEIGHT as i32 - y * 32 - 48)));
            player.set_coins(player.coins as i32 + 1);
            player.set_score(player.score + 200);
            music_manager.play_chunk(ChunkState::COIN);
            l_map_x_y.start_block_animation();
        }

        let block_id = match self.level_type {
            0 | 4 => 9,
            1 => 56,
            _ => 80,
        };
        l_map_x_y.set_block_id(block_id);
        self.check_collision_on_top_of_the_block(
            x,
            y,
            player,
            music_manager,
            map_resource,
            time_system,
        );
    }

    pub fn block_use(
        &mut self,
        x: i32,
        y: i32,
        block_id: i32,
        pos: i32,
        player: &mut Player,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
        time_system: &TimerSubsystem,
    ) -> bool {
        let mut l_map_x_y =
            std::mem::replace(&mut self.l_map[x as usize][y as usize], MapLevel::from(0));
        let minion_id = self.get_list_id(x * 32);

        if pos == 0 {
            match block_id {
                8 | 55 => {
                    self.do_block_8_or_55_job(
                        &mut l_map_x_y,
                        map_resource,
                        music_manager,
                        player,
                        time_system,
                        minion_id,
                        x,
                        y,
                    );
                }
                13 | 28 | 81 => {
                    self.do_block_13_28_81_work(
                        &mut l_map_x_y,
                        map_resource,
                        music_manager,
                        player,
                        time_system,
                        minion_id,
                        x,
                        y,
                    );
                }
                24 => {
                    self.do_block_24_job(
                        &mut l_map_x_y,
                        player,
                        map_resource,
                        music_manager,
                        time_system,
                        minion_id,
                        x,
                        y,
                    );
                }
                128 | 129 => {
                    self.spawn_vine(music_manager, map_resource, x, y);
                    l_map_x_y.set_block_id(if block_id == 128 { 9 } else { 56 });
                    l_map_x_y.start_block_animation();
                }
                _ => {}
            }
        }

        if pos == 1 {
            match block_id {
                21 | 23 | 31 | 33 | 98 | 100 | 113 | 115 | 137 | 139 | 177 | 179 => {
                    self.pipe_use(player);
                }
                40 | 41 | 123 | 124 | 182 => {
                    self.end_use(event, player, music_manager, map_resource);
                }
                82 => {
                    self.end_boss(event, player, music_manager);
                }
                _ => {}
            };
        }

        match block_id {
            29 | 71 | 72 | 73 => {
                l_map_x_y.set_block_id(if self.level_type == 2 { 94 } else { 0 });
                player.add_coin();
                music_manager.play_chunk(ChunkState::COIN);
                self.l_map[x as usize][y as usize] = l_map_x_y;
                return false;
            }
            36 | 38 | 60 | 62 | 103 | 105 | 118 | 120 => {
                self.pipe_use(player);
            }
            127 => {
                self.end_bonus(event, player);
            }
            169 => {
                self.tp_use();
            }
            170 => {
                self.tp_use2();
            }
            171 => {
                self.tp_use3();
            }
            _ => {}
        };

        self.l_map[x as usize][y as usize] = l_map_x_y;

        true
    }

    pub fn level_name(&self) -> String {
        format!(
            "{}-{}",
            1 + self.current_level_id / 4,
            self.current_level_id % 4 + 1
        )
    }

    pub fn draw_game_layout(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: &mut Text,
        menu_manager: &mut MenuManager,
        player: &mut Player,
    ) {
        text.draw_with_default_font_size(canvas, "MARIO".to_string(), 54, 16);
        // 绘制左上角 mario 的得分
        text.draw_with_default_font_size(canvas, format!("{:06}", player.score), 54, 32);
        text.draw_with_default_font_size(canvas, "WORLD".to_string(), 462, 16);
        // 绘制右上角的关卡号码
        text.draw_with_default_font_size(canvas, self.level_name(), 480, 32);

        // 绘制闪烁的硬币图片
        if self.level_type != 1 {
            self.block[2].draw(canvas, 268, 32);
        } else {
            self.block[57].draw(canvas, 268, 32);
        }

        text.draw_with_default_font_size(canvas, "x".to_string(), 286, 32);
        text.draw_with_default_font_size(canvas, format!("{:02}", player.coins), 302, 32);
        text.draw_with_default_font_size(canvas, "TIME".to_string(), 672, 16);

        match menu_manager.current_game_state {
            GameState::Game => {
                text.draw_with_default_font_size(canvas, format!("{:03}", self.map_time), 680, 32);
            }
            _ => {}
        };
    }

    fn clear_map(&mut self, map_resource: &mut MapResource, event: &mut Event) {
        self.l_map.clear();
        self.map_width = 0;
        self.map_height = 0;
        map_resource.flag = None;
        event.set_event_type_id(EventType::Normal);
        self.clear_level_text();
    }

    fn clear_level_text(&mut self) {
        self.level_text.clear();
    }

    pub fn clear_pipe_events(&mut self) {
        self.pipe.clear();
    }

    fn create_map(&mut self, map_resource: &mut MapResource) {
        for _ in (0..self.map_width).step_by(5) {
            map_resource.l_minion.push(Vec::new());
        }
        map_resource.l_minion_list_size = map_resource.l_minion.len() as i32;

        for _ in 0..self.map_width {
            let v: Vec<MapLevel> = (0..self.map_height)
                .into_iter()
                .map(|_| MapLevel::from(0))
                .collect();
            self.l_map.push(v);
        }

        self.set_underwater(false);
        self.btp = false;
    }

    pub fn add_text(&mut self, x: i32, y: i32, text: String) {
        self.level_text.push(LevelText::from((x, y), text));
    }

    pub fn add_vine(
        &mut self,
        x: i32,
        y: i32,
        minion_state: i32,
        block_id: i32,
        music_manager: &mut MusicManager,
        map_resource: &mut MapResource,
    ) {
        let vine = Vine::from((x, y), minion_state, block_id);
        let l_minion_id = self.get_list_id(x) as usize;
        map_resource.l_minion[l_minion_id].push(vine.into());

        if minion_state == 0 {
            music_manager.play_chunk(ChunkState::VINE);
        }
    }

    pub fn add_points(&mut self, x: i32, y: i32, text: String, width: i32, height: i32) {
        self.points
            .push(Points::from_wh((x, y), text, width, height));
    }

    /// move_direction只能是 Direction::Left 或 Direction::Right
    pub fn add_goombas(
        &mut self,
        x: i32,
        y: i32,
        move_direction: Direction,
        map_resource: &mut MapResource,
    ) {
        let l_minion_id = self.get_list_id(x) as usize;
        let block_id = match self.level_type {
            0 | 4 => 0,
            1 => 8,
            _ => 10,
        };
        let goombas = Goombas::from((x, y), block_id, move_direction);
        map_resource.l_minion[l_minion_id].push(goombas.into());
    }

    /// move_direction只能是 Direction::Left 或 Direction::Right
    pub fn add_koppa(
        &mut self,
        x: i32,
        y: i32,
        minion_state: i32,
        move_direction: Direction,
        map_resource: &mut MapResource,
    ) {
        let block_id = match minion_state {
            0 | 3 => match self.level_type {
                0 | 4 => 7,
                1 => 14,
                _ => 17,
            },
            1 => match self.level_type {
                0 | 4 => 4,
                1 => 12,
                _ => 15,
            },
            2 => match self.level_type {
                0 | 4 => 5,
                1 => 13,
                _ => 16,
            },
            _ => panic!("wrong minion state when add koppa to map {}", minion_state),
        };

        let minion_id = self.get_list_id(x) as usize;
        let koppa = Koppa::from(x, y, minion_state, move_direction, block_id);
        map_resource.l_minion[minion_id].push(koppa.into());
    }

    pub fn add_beetle(
        &mut self,
        x: i32,
        y: i32,
        move_direction: Direction,
        map_resource: &mut MapResource,
    ) {
        let beetle = Beetle::from(x, y, move_direction, self);
        let minion_id = self.get_list_id(x);
        map_resource.l_minion[minion_id as usize].push(beetle.into());
    }

    pub fn add_plant(
        &mut self,
        x: i32,
        y: i32,
        time_system: &TimerSubsystem,
        map_resource: &mut MapResource,
    ) {
        let minion_id = self.get_list_id(x);
        let block_id = match self.level_type {
            0 | 4 => 18,
            _ => 19,
        };
        let plant = Plant::from(x, y, block_id, self, time_system);
        map_resource.l_minion[minion_id as usize].push(plant.into());
    }

    pub fn add_toad(&mut self, x: i32, y: i32, peach: bool, map_resource: &mut MapResource) {
        let minion_id = self.get_list_id(x);
        let toad = Toad::from(x, y, peach);
        map_resource.l_minion[minion_id as usize].push(toad.into());
    }

    pub fn add_squid(&mut self, x: i32, y: i32, map_resource: &mut MapResource) {
        let minion_id = self.get_list_id(x);
        let squid = Squid::from(x, y);
        map_resource.l_minion[minion_id as usize].push(squid.into());
    }

    pub fn add_hammer(
        &mut self,
        x: i32,
        y: i32,
        move_direction: Direction,
        map_resource: &mut MapResource,
    ) {
        let minion_id = self.get_list_id(x);
        let hammer = Hammer::from(x, y, move_direction, self);
        map_resource.l_minion[minion_id as usize].push(hammer.into());
    }

    pub fn add_hammer_bro(&mut self, x: i32, y: i32, map_resource: &mut MapResource) {
        let minion_id = self.get_list_id(x);
        let hammer_bro = HammerBro::from(x, y, self);
        map_resource.l_minion[minion_id as usize].push(hammer_bro.into());
    }

    pub fn add_fireball(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        slice_id: i32,
        move_direction: Direction,
        map_resource: &mut MapResource,
    ) {
        let minion_id = self.get_list_id(x);
        for i in 0..width {
            let fireball = Fireball::from(x + 8, y + 8, 14 * i, slice_id, move_direction);
            map_resource.l_minion[minion_id as usize].push(fireball.into());
        }
    }

    pub fn add_spikey(&mut self, x: i32, y: i32, map_resource: &mut MapResource) {
        let minion_id = self.get_list_id(x);
        let spikey = Spikey::from(x, y);
        map_resource.l_minion[minion_id as usize].push(spikey.into());
    }

    pub fn add_player_fireball(
        &mut self,
        x: i32,
        y: i32,
        move_direction: Direction,
        map_resource: &mut MapResource,
    ) {
        let minion_id = self.get_list_id(x);
        let player_fireball = PlayerFireball::from(x, y, move_direction);
        map_resource.l_minion[minion_id as usize].push(player_fireball.into());
    }

    pub fn add_bowser(
        &mut self,
        x: i32,
        y: i32,
        spawn_hammer: bool,
        map_resource: &mut MapResource,
    ) {
        let minion_id = self.get_list_id(x);
        let bowser = Bowser::from(x as f32, y as f32, spawn_hammer);
        map_resource.l_minion[minion_id as usize].push(bowser.into());
    }

    pub fn add_upfire(&mut self, x: i32, y_end: i32, map_resource: &mut MapResource) {
        let minion_id = self.get_list_id(x);
        let upfire = Upfire::from(x, y_end);
        map_resource.l_minion[minion_id as usize].push(upfire.into());
    }

    pub fn add_fire(&mut self, x: f32, y: f32, to_y_pos: i32, map_resource: &mut MapResource) {
        let minion_id = self.get_list_id(x as i32);
        let fire = Fire::from(x, y, to_y_pos);
        map_resource.l_minion[minion_id as usize].push(fire.into());
    }

    pub fn add_cheep(
        &mut self,
        x: i32,
        y: i32,
        minion_type: i32,
        move_speed: i32,
        move_direction: Direction,
        map_resource: &mut MapResource,
    ) {
        let minion_id = self.get_list_id(x as i32);
        let cheep = Cheep::from(x, y, minion_type, move_speed, move_direction);
        map_resource.l_minion[minion_id as usize].push(cheep.into());
    }

    pub fn add_cheep_spawner(
        &mut self,
        x: i32,
        x_end: i32,
        time_system: &TimerSubsystem,
        map_resource: &mut MapResource,
    ) {
        let minion_id = self.get_list_id(x as i32);
        let cheep_spawner = CheepSpawner::from(x, x_end, time_system);
        map_resource.l_minion[minion_id as usize].push(cheep_spawner.into());
    }

    // https://gaussian-splat-lite-preview.vercel.app/examples/#bubble-portals

    // https://github.com/WilliamLiu-1997/Gaussian-Splat-Lite
    //

    pub fn add_bubble(&mut self, x: i32, y: i32) {
        self.bubble.push(Bubble::from(x, y));
    }

    pub fn add_lakito(&mut self, x: i32, y: i32, max_x_pos: i32, map_resource: &mut MapResource) {
        let minion_id = self.get_list_id(x as i32);
        let lakito = Lakito::from(x, y, max_x_pos);
        map_resource.l_minion[minion_id as usize].push(lakito.into());
    }

    pub fn add_spring(&mut self, x: i32, y: i32, map_resource: &mut MapResource) {
        let minion_id = self.get_list_id(x as i32);
        let spring = Spring::from(x, y, self);
        map_resource.l_minion[minion_id as usize].push(spring.into());
    }

    pub fn add_bullet_bill_spawner(
        &mut self,
        x: i32,
        y: i32,
        minion_state: i32,
        map_resource: &mut MapResource,
    ) {
        let minion_id = self.get_list_id((x as i32) * 32);
        let bullet_bill_spawner = BulletBillSpawner::from(x, y, minion_state);
        map_resource.l_minion[minion_id as usize].push(bullet_bill_spawner.into());
    }

    pub fn add_bullet_bill(
        &mut self,
        x: i32,
        y: i32,
        minion_state: i32,
        player: &mut Player,
        music_manager: &mut MusicManager,
        map_resource: &mut MapResource,
    ) {
        let minion_id = self.get_list_id(x);
        let bullet_bill = BulletBill::from(x, y, minion_state, player, self, music_manager);
        map_resource.l_minion[minion_id as usize].push(bullet_bill.into());
    }

    pub fn struct_bush(&mut self, x: i32, y: i32, size: i32) {
        // left, right
        for i in 0..size {
            self.l_map[(x + i) as usize][(y + i) as usize].set_block_id(5);
            self.l_map[(x + size + 1 + i) as usize][(y + size - 1 - i) as usize].set_block_id(6);
        }

        // center left, center right
        let mut k = 1;
        for i in 0..(size - 1) {
            let block_id = if i % 2 == 0 { 3 } else { 4 };
            for j in 0..k {
                self.l_map[(x + 1 + i) as usize][(y + j) as usize].set_block_id(block_id);
                self.l_map[(x + size * 2 - 1 - i) as usize][(y + j) as usize]
                    .set_block_id(block_id);
            }
            k += 1;
        }

        // center
        for i in 0..size {
            let block_id = if i % 2 == 0 && size != 1 { 4 } else { 3 };
            self.l_map[(x + size) as usize][(y + i) as usize].set_block_id(block_id);
        }

        // top
        self.l_map[(x + size) as usize][(y + size) as usize].set_block_id(7);
    }

    pub fn struct_cloud(&mut self, x: i32, y: i32, size: i32) {
        // left
        self.l_map[x as usize][y as usize].set_block_id(if self.level_type == 3 {
            148
        } else {
            14
        });
        self.l_map[x as usize][(y + 1) as usize].set_block_id(15);

        let block_id_1 = if self.level_type == 3 { 149 } else { 16 };
        let block_id_2 = if self.level_type == 3 { 150 } else { 17 };
        for i in 0..size {
            self.l_map[(x + 1 + i) as usize][y as usize].set_block_id(block_id_1);
            self.l_map[(x + 1 + i) as usize][(y + 1) as usize].set_block_id(block_id_2);
        }

        self.l_map[(x + size + 1) as usize][y as usize].set_block_id(18);
        self.l_map[(x + size + 1) as usize][(y + 1) as usize].set_block_id(19);
    }

    pub fn struct_grass(&mut self, x: i32, y: i32, size: i32) {
        self.l_map[x as usize][y as usize].set_block_id(10);
        for i in 0..size {
            self.l_map[(x + 1 + i) as usize][y as usize].set_block_id(11);
        }
        self.l_map[(x + size + 1) as usize][y as usize].set_block_id(12);
    }

    pub fn struct_gnd(&mut self, x: i32, y: i32, width: i32, height: i32) {
        let block_id = match self.level_type {
            0 | 4 => 1,
            1 => 26,
            2 => 92,
            6 => 166,
            7 => 181,
            _ => 75,
        };
        for i in 0..width {
            for j in 0..height {
                self.l_map[(x + i) as usize][(y + j) as usize].set_block_id(block_id);
            }
        }
    }

    pub fn struct_gnd2(&mut self, x: i32, y: i32, size: i32, direction: Direction) {
        let block_id = match self.level_type {
            0 | 4 => 25,
            3 => 167,
            _ => 27,
        };
        match direction {
            Direction::Left => {
                let mut k = 1;
                for i in 0..size {
                    for j in 0..k {
                        self.l_map[(x + i) as usize][(y + j) as usize].set_block_id(block_id);
                    }
                    k += 1;
                }
            }
            Direction::Right => {
                let mut k = 1;
                for i in 0..size {
                    for j in 0..k {
                        self.l_map[(x + size - 1 - i) as usize][(y + j) as usize]
                            .set_block_id(block_id);
                    }
                    k += 1;
                }
            }
            _ => {}
        };
    }

    pub fn struct_gnd2_with_size(&mut self, x: i32, y: i32, width: i32, height: i32) {
        let block_id = match self.level_type {
            0 | 4 => 25,
            3 => 167,
            _ => 27,
        };
        for i in 0..width {
            for j in 0..height {
                self.l_map[(x + i) as usize][(y + j) as usize].set_block_id(block_id);
            }
        }
    }

    pub fn struct_block_q(&mut self, x: i32, y: i32, width: i32) {
        let block_id = match self.level_type {
            0 | 4 => 8,
            _ => 55,
        };
        for i in 0..width {
            self.l_map[(x + i) as usize][y as usize].set_block_id(block_id);
        }
    }

    pub fn struct_block_q2(&mut self, x: i32, y: i32, width: i32) {
        let block_id = 24;
        for i in 0..width {
            self.l_map[(x + i) as usize][y as usize].set_block_id(block_id);
        }
    }

    pub fn struct_brick(&mut self, x: i32, y: i32, width: i32, height: i32) {
        let block_id = match self.level_type {
            0 | 4 => 13,
            3 => 81,
            _ => 28,
        };
        for i in 0..width {
            for j in 0..height {
                self.l_map[(x + i) as usize][(y + j) as usize].set_block_id(block_id);
            }
        }
    }

    pub fn struct_pipe(&mut self, x: i32, y: i32, height: i32) {
        let block_id_1 = match self.level_type {
            0 => 20,
            2 => 97,
            4 => 112,
            5 => 136,
            3 => 176,
            7 => 172,
            _ => 30,
        };
        let block_id_2 = match self.level_type {
            0 => 22,
            2 => 99,
            4 => 114,
            5 => 138,
            3 => 178,
            7 => 174,
            _ => 32,
        };
        let block_id_3 = match self.level_type {
            0 => 21,
            2 => 98,
            4 => 113,
            5 => 137,
            3 => 177,
            7 => 173,
            _ => 31,
        };
        let block_id_4 = match self.level_type {
            0 => 23,
            2 => 100,
            4 => 115,
            5 => 139,
            3 => 179,
            7 => 175,
            _ => 33,
        };
        for i in 0..height {
            self.l_map[x as usize][(y + i) as usize].set_block_id(block_id_1);
            self.l_map[(x + 1) as usize][(y + i) as usize].set_block_id(block_id_2);
        }

        self.l_map[x as usize][(y + height) as usize].set_block_id(block_id_3);
        self.l_map[(x + 1) as usize][(y + height) as usize].set_block_id(block_id_4);
    }

    pub fn struct_end(&mut self, x: i32, y: i32, height: i32, map_resource: &mut MapResource) {
        // 旗杆子
        let block_id = if self.level_type == 4 { 123 } else { 40 };
        for i in 0..height {
            self.l_map[x as usize][(y + i) as usize].set_block_id(block_id);
        }

        // 旗
        map_resource.flag = Some(Flag::from(x * 32 - 16, y + height + 72, self));

        // 旗杆子顶部的球
        let block_id = if self.level_type == 4 { 124 } else { 41 };
        self.l_map[x as usize][(y + height) as usize].set_block_id(block_id);

        for i in (y + height + 1)..(y + height + 4) {
            self.l_map[x as usize][i as usize].set_block_id(182);
        }
    }

    pub fn struct_castle_small(&mut self, x: i32, y: i32) {
        let block_id = if self.level_type == 3 { 155 } else { 43 };
        let block_id_2 = if self.level_type == 3 { 159 } else { 47 };
        for i in 0..2 {
            self.l_map[x as usize][(y + i) as usize].set_block_id(block_id);
            self.l_map[(x + 1) as usize][(y + i) as usize].set_block_id(block_id);
            self.l_map[(x + 3) as usize][(y + i) as usize].set_block_id(block_id);
            self.l_map[(x + 4) as usize][(y + i) as usize].set_block_id(block_id);
            self.l_map[(x + 2) as usize][(y + i) as usize].set_block_id(block_id_2);
        }
        let block_id = if self.level_type == 3 { 158 } else { 46 };
        self.l_map[(x + 2) as usize][(y + 1) as usize].set_block_id(block_id);

        for i in 0..5 {
            let block_id = if i == 0 || i == 4 {
                if self.level_type == 3 { 157 } else { 45 }
            } else {
                if self.level_type == 3 { 156 } else { 44 }
            };
            self.l_map[(x + i) as usize][(y + 2) as usize].set_block_id(block_id);
        }

        let block_id_1 = if self.level_type == 3 { 160 } else { 48 };
        let block_id_2 = if self.level_type == 3 { 155 } else { 43 };
        let block_id_3 = if self.level_type == 3 { 161 } else { 49 };
        self.l_map[(x + 1) as usize][(y + 3) as usize].set_block_id(block_id_1);
        self.l_map[(x + 2) as usize][(y + 3) as usize].set_block_id(block_id_2);
        self.l_map[(x + 3) as usize][(y + 3) as usize].set_block_id(block_id_3);

        let block_id = if self.level_type == 3 { 157 } else { 45 };
        for i in 0..3 {
            self.l_map[(x + i + 1) as usize][(y + 4) as usize].set_block_id(block_id);
        }
    }

    pub fn struct_pipe_vertical(&mut self, x: i32, y: i32, height: i32) {
        let block_id_1 = match self.level_type {
            0 => 20,
            2 => 97,
            4 => 112,
            _ => 30,
        };
        let block_id_2 = match self.level_type {
            0 => 22,
            2 => 99,
            4 => 114,
            _ => 32,
        };
        for i in 0..(height + 1) {
            self.l_map[x as usize][(y + i) as usize].set_block_id(block_id_1);
            self.l_map[(x + 1) as usize][(y + i) as usize].set_block_id(block_id_2);
        }
    }

    pub fn struct_pipe_horizontal(&mut self, x: i32, y: i32, width: i32) {
        let block_id_1 = match self.level_type {
            0 => 62,
            2 => 105,
            4 => 120,
            _ => 38,
        };
        let block_id_2 = match self.level_type {
            0 => 60,
            2 => 103,
            4 => 118,
            _ => 36,
        };
        self.l_map[x as usize][y as usize].set_block_id(block_id_1);
        self.l_map[x as usize][(y + 1) as usize].set_block_id(block_id_2);

        let block_id_1 = match self.level_type {
            0 => 61,
            2 => 104,
            4 => 119,
            _ => 37,
        };
        let block_id_2 = match self.level_type {
            0 => 59,
            2 => 102,
            4 => 117,
            _ => 35,
        };
        for i in 0..width {
            self.l_map[(x + 1 + i) as usize][y as usize].set_block_id(block_id_1);
            self.l_map[(x + 1 + i) as usize][(y + 1) as usize].set_block_id(block_id_2);
        }

        let block_id_1 = match self.level_type {
            0 => 58,
            2 => 101,
            4 => 116,
            _ => 34,
        };
        let block_id_2 = match self.level_type {
            0 => 63,
            2 => 106,
            4 => 121,
            _ => 39,
        };
        self.l_map[(x + 1 + width) as usize][y as usize].set_block_id(block_id_1);
        self.l_map[(x + 1 + width) as usize][(y + 1) as usize].set_block_id(block_id_2);
    }

    pub fn struct_coins(&mut self, x: i32, y: i32, width: i32, height: i32) {
        let block_id = match self.level_type {
            0 | 4 => 71,
            1 => 29,
            2 => 73,
            _ => 29,
        };
        for i in 0..width {
            for j in 0..height {
                self.l_map[(x + i) as usize][(y + j) as usize].set_block_id(block_id);
            }
        }
    }

    pub fn start_level_animation(&mut self, player: &mut Player, event: &mut Event) {
        event.set_new_underwater(false);

        match self.current_level_id {
            1 => {
                player.reset_jump();
                player.stop_move();

                event.reset_data();
                event.set_speed(2);
                event.set_new_level_type(1);
                event.set_delay(150);
                event.set_new_current_level(1);
                event.set_new_map_x(0);
                event.set_new_player_xy((96, 64));
                event.set_new_move_map(true);

                for (animation_type, length) in [
                    (AnimationType::RIGHT, 7 * 32 + 4),
                    (AnimationType::PLAYPIPERIGHT, 1),
                    (AnimationType::RIGHT, 1 * 32 - 2),
                    (AnimationType::NOTHING, 75),
                ] {
                    event.old_dir.push(animation_type);
                    event.old_length.push(length);
                }

                for xy in [(220, 2), (220, 3)] {
                    event.redraw_xy.push(xy);
                }
            }
            5 => {
                player.reset_jump();
                player.stop_move();

                event.reset_data();
                event.set_speed(2);
                event.set_new_level_type(2);
                event.set_delay(150);
                event.set_new_current_level(5);
                event.set_new_map_x(0);
                event.set_new_player_xy((96, 64));
                event.set_new_move_map(true);
                event.set_new_underwater(true);

                for (animation_type, length) in [
                    (AnimationType::RIGHT, 7 * 32 + 4),
                    (AnimationType::PLAYPIPERIGHT, 1),
                    (AnimationType::RIGHT, 1 * 32 - 2),
                    (AnimationType::NOTHING, 75),
                ] {
                    event.old_dir.push(animation_type);
                    event.old_length.push(length);
                }

                for xy in [(230, 2), (230, 3)] {
                    event.redraw_xy.push(xy);
                }
            }
            13 => {
                player.reset_jump();
                player.stop_move();

                event.reset_data();
                event.set_speed(2);
                event.set_new_level_type(1);
                event.set_delay(150);
                event.set_new_current_level(self.current_level_id);
                event.set_new_map_x(0);
                event.set_new_player_xy((96, 64));
                event.set_new_move_map(true);

                for (animation_type, length) in [
                    (AnimationType::RIGHT, 7 * 32 + 4),
                    (AnimationType::PLAYPIPERIGHT, 1),
                    (AnimationType::RIGHT, 1 * 32 - 2),
                    (AnimationType::NOTHING, 75),
                ] {
                    event.old_dir.push(animation_type);
                    event.old_length.push(length);
                }

                for xy in [(250, 2), (250, 3)] {
                    event.redraw_xy.push(xy);
                }
            }
            25 => {
                player.reset_jump();
                player.stop_move();

                event.reset_data();
                event.set_speed(2);
                event.set_new_level_type(2);
                event.set_delay(150);
                event.set_new_current_level(25);
                event.set_new_map_x(0);
                event.set_new_player_xy((96, 64));
                event.set_new_move_map(true);
                event.set_new_underwater(true);

                for (animation_type, length) in [
                    (AnimationType::RIGHT, 7 * 32 + 4),
                    (AnimationType::PLAYPIPERIGHT, 1),
                    (AnimationType::RIGHT, 1 * 32 - 2),
                    (AnimationType::NOTHING, 75),
                ] {
                    event.old_dir.push(animation_type);
                    event.old_length.push(length);
                }

                for xy in [(230, 2), (230, 3)] {
                    event.redraw_xy.push(xy);
                }
            }
            26 => {
                player.reset_jump();
                player.stop_move();

                event.reset_data();
                event.set_speed(2);
                event.set_new_level_type(2);
                event.set_delay(150);
                event.set_new_current_level(26);
                event.set_new_map_x(0);
                event.set_new_player_xy((96, 64));
                event.set_new_move_map(true);
                event.set_new_underwater(true);

                for (animation_type, length) in [
                    (AnimationType::RIGHT, 7 * 32 + 4),
                    (AnimationType::PLAYPIPERIGHT, 1),
                    (AnimationType::RIGHT, 1 * 32 - 2),
                    (AnimationType::NOTHING, 75),
                ] {
                    event.old_dir.push(animation_type);
                    event.old_length.push(length);
                }

                for xy in [(230, 2), (230, 3)] {
                    event.redraw_xy.push(xy);
                }
            }
            _ => {}
        };
    }

    pub fn set_background_color(&self, canvas: &mut Canvas<Window>) {
        match self.level_type {
            0 | 2 => {
                canvas.set_draw_color((93, 148, 252, 255));
            }
            1 | 3 | 4 => {
                canvas.set_draw_color((0, 0, 0, 255));
            }
            _ => {
                canvas.set_draw_color((93, 148, 252, 255));
            }
        };
    }

    pub fn get_start_block(&self) -> i32 {
        (-self.x as i32 - (-self.x as i32) % 32) / 32 as i32
    }

    pub fn get_end_block(&self) -> i32 {
        (-self.x as i32 - (-self.x as i32) % 32 + GAME_WIDTH as i32) / 32 + 2
    }

    pub fn draw_map(
        &mut self,
        canvas: &mut Canvas<Window>,
        map_resource: &mut MapResource,
        text: &mut Text,
    ) {
        map_resource.flag.as_mut().and_then(|flag| {
            flag.draw_castle_flag(canvas, self, 51);
            Some(())
        });

        let mut i = self.get_start_block();
        let end = self.get_end_block();
        let map_width = self.map_width;
        let map_height = self.map_height;
        let x_pos = self.x as i32;
        while i < end && i < map_width {
            for j in (0..map_height).rev() {
                let block_id = self.l_map[i as usize][j as usize].block_id;
                let y_pos = self.l_map[i as usize][j as usize].update_y();
                if block_id != 0 {
                    self.block[block_id as usize].draw(
                        canvas,
                        32 * i + x_pos,
                        GAME_HEIGHT as i32 - 32 * j - 16 - y_pos,
                    );
                }
            }
            i += 1;
        }

        map_resource.flag.as_mut().and_then(|flag| {
            flag.draw(self, canvas, text);
            Some(())
        });
    }

    pub fn draw(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: &mut Text,
        menu_manager: &mut MenuManager,
        player: &mut Player,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
    ) {
        self.draw_map(canvas, map_resource, text);

        for platform in map_resource.platform.iter_mut() {
            platform.draw(canvas, self);
        }

        self.draw_minions(canvas, map_resource, music_manager);

        for points in self.points.iter_mut() {
            points.draw(canvas, text, self.x as i32);
        }

        for coin in map_resource.coin.iter_mut() {
            coin.draw(canvas, self);
        }

        for block_debris in map_resource.block_debris.iter_mut() {
            block_debris.draw(canvas, self);
        }

        for level_text in self.level_text.iter() {
            text.draw_with_default_font_size(
                canvas,
                level_text.text.clone(),
                level_text.xy.0,
                level_text.xy.1,
            );
        }

        for bubble in self.bubble.iter_mut() {
            let cimg = self.block[bubble.block_id as usize]
                .borrow_sprite_mut()
                .get_current_texture();
            bubble.draw(cimg, canvas, self.x as i32);
        }

        player.draw(canvas, self, menu_manager, music_manager, event);

        if self.in_event {
            event.draw(canvas, self);
        }

        self.draw_game_layout(canvas, text, menu_manager, player);
    }

    pub fn draw_minions(
        &mut self,
        canvas: &mut Canvas<Window>,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
    ) {
        for minion_container in map_resource.l_minion.iter_mut() {
            for minion in minion_container.iter_mut() {
                minion.draw(canvas, self, music_manager);
            }
        }
    }

    pub fn moving_map(
        &mut self,
        player: &mut Player,
        map_resource: &mut MapResource,
        music_manager: &mut MusicManager,
        event: &mut Event,
        cfg: &mut CFG,
        time_system: &TimerSubsystem,
        x_offset: i32,
    ) {
        if self.x as i32 + x_offset > 0 {
            player.update_x(
                self,
                map_resource,
                music_manager,
                event,
                cfg,
                time_system,
                x_offset - self.x as i32,
            );
            self.x = 0f32;
        } else {
            self.x += x_offset as f32;
        }
    }
}

fn compare_minion(
    minion_ik: &mut Box<dyn LikeMinion>,
    minion_ij: &mut Box<dyn LikeMinion>,
    time_system: &TimerSubsystem,
    player: &mut Player,
    map: &mut Map,
    music_manager: &mut MusicManager,
) {
    if minion_ik.collise_only_with_player() || minion_ik.get_dead_time() >= 0 {
        return;
    }

    let (minion_ij_x, minion_ij_y) = minion_ij.get_xy();
    let (minion_ik_x, minion_ik_y) = minion_ik.get_xy();

    let minion_ij_hit_box_x = minion_ij.get_hit_box().0 as f32;
    let minion_ij_hit_box_y = minion_ij.get_hit_box().1 as f32;
    let minion_ik_hit_box_x = minion_ik.get_hit_box().0 as f32;
    let minion_ik_hit_box_y = minion_ik.get_hit_box().1 as f32;

    let minion_ij_x_end = minion_ij_x + minion_ij_hit_box_x;
    let minion_ik_x_end = minion_ik_x + minion_ik_hit_box_x;
    let minion_ik_y_end = minion_ik_y + minion_ik_hit_box_y;
    let minion_ij_y_end = minion_ij_y + minion_ij_hit_box_y;

    let vertical_overlap = minion_ij_y <= minion_ik_y_end && minion_ij_y_end >= minion_ik_y_end
        || minion_ik_y <= minion_ij_y_end && minion_ik_y_end >= minion_ij_y_end;

    loop {
        if minion_ij_x < minion_ik_x {
            if minion_ij_x_end >= minion_ik_x
                && minion_ij_x_end <= minion_ik_x_end
                && vertical_overlap
            {
                break;
            }
            return;
        }

        if minion_ik_x_end >= minion_ij_x && minion_ik_x_end <= minion_ij_x_end && vertical_overlap
        {
            break;
        }
        return;
    }

    if minion_ij.get_kill_other_units()
        && minion_ij.get_move_speed() > 0
        && minion_ik.get_minion_spawned()
    {
        minion_ik.set_minion_state(-2, time_system, player, map, music_manager);
        minion_ij.collision_with_another_unit();
    }

    if minion_ik.get_kill_other_units()
        && minion_ik.get_move_speed() > 0
        && minion_ij.get_minion_spawned()
    {
        minion_ij.set_minion_state(-2, time_system, player, map, music_manager);
        minion_ik.collision_with_another_unit();
    }

    if minion_ij_y - 4f32 <= minion_ik_y_end && minion_ij_y + 4f32 >= minion_ik_y_end {
        minion_ik.set_on_another_minion(true);
    } else if minion_ik_y - 4f32 <= minion_ij_y_end && minion_ik_y + 4f32 >= minion_ij_y_end {
        minion_ij.set_on_another_minion(true);
    } else {
        minion_ij.collision_effect();
        minion_ik.collision_effect();
    }
}
