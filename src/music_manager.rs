use sdl2::{
    mixer::{Channel, Chunk, Music, open_audio},
    sys::mixer::MIX_DEFAULT_FORMAT,
};

use crate::{
    enums::{ChunkState, MusicState},
    event::Event,
    map::Map,
};

/// MusicManager对应的是cpp版的Music
pub struct MusicManager<'a> {
    pub volume: i32,
    pub music_stopped: bool,
    pub current_music_state: MusicState,
    music_vec: Vec<Music<'a>>,
    chunk_vec: Vec<Chunk>,
}

#[allow(unused_assignments)]
impl<'a> MusicManager<'a> {
    pub fn new() -> Self {
        open_audio(44100, MIX_DEFAULT_FORMAT as u16, 2, 2048).expect("fail to open audio");

        let wav_names = [
            "overworld",
            "overworld-fast",
            "underground",
            "underground-fast",
            "underwater",
            "underwater-fast",
            "castle",
            "castle-fast",
            "lowtime",
            "starmusic",
            "starmusic-fast",
            "scorering",
        ];
        let music_vec: Vec<Music> = wav_names
            .into_iter()
            .map(|wav_name| load_music(wav_name))
            .collect();

        let chunk_music_names = [
            "coin",
            "blockbreak",
            "blockhit",
            "boom",
            "bowserfall",
            "bridgebreak",
            "bulletbill",
            "death",
            "fire",
            "fireball",
            "gameover",
            "intermission",
            "jump",
            "jumpbig",
            "levelend",
            "lowtime",
            "mushroomappear",
            "mushroomeat",
            "oneup",
            "pause",
            "shrink",
            "rainboom",
            "shot",
            "shrink",
            "stomp",
            "swim",
            "vine",
            "castleend",
            "princessmusic",
        ];
        let chunk_vec: Vec<Chunk> = chunk_music_names
            .into_iter()
            .map(|chunk_name| load_chunk(chunk_name))
            .collect();

        let volume = 100;
        Music::set_volume(volume);

        MusicManager {
            volume,
            music_stopped: true,
            current_music_state: MusicState::NOTHING,
            music_vec,
            chunk_vec,
        }
    }

    pub fn change_music(
        &mut self,
        map: &mut Map,
        event: &Event,
        music_by_level: bool,
        force: bool,
    ) {
        let mut music_state = self.current_music_state;

        if music_by_level {
            if map.in_event && event.in_event {
                music_state = MusicState::NOTHING;
                self.play_chunk(ChunkState::INTERMISSION);
            } else {
                music_state = match map.current_level_type() {
                    0 | 4 => {
                        if map.map_time > 90 {
                            MusicState::OVERWORLD
                        } else {
                            MusicState::OVERWORLDFAST
                        }
                    }
                    1 => {
                        if map.map_time > 90 {
                            MusicState::UNDERWORLD
                        } else {
                            MusicState::UNDERWORLDFAST
                        }
                    }
                    2 => {
                        if map.map_time > 90 {
                            MusicState::UNDERWATER
                        } else {
                            MusicState::UNDERWATERFAST
                        }
                    }
                    3 => {
                        if map.map_time > 90 {
                            MusicState::CASTLE
                        } else {
                            MusicState::CASTLEFAST
                        }
                    }
                    100 => {
                        self.play_chunk(ChunkState::INTERMISSION);
                        map.set_level_type(0);
                        MusicState::NOTHING
                    }
                    _ => MusicState::NOTHING,
                }
            }

            if self.current_music_state != music_state || force {
                self.stop_music();
                self.current_music_state = music_state;
                self.play_music();
            }
        }
    }

    pub fn set_volume(&mut self, volume: i32) {
        self.volume = volume;
        Music::set_volume(volume);
    }

    pub fn play_music(&mut self) {
        match self.current_music_state {
            MusicState::NOTHING => {
                self.stop_music();
            }
            _ => {
                let id = self.current_music_state as usize - 1;
                let _ = self.music_vec[id].play(-1);
                self.music_stopped = false;
            }
        }
    }

    pub fn play_the_music(&mut self, music_state: MusicState) {
        match music_state {
            MusicState::NOTHING => {
                self.stop_music();
            }
            _ => {
                let id = music_state as usize - 1;
                let _ = self.music_vec[id].play(-1);
                self.music_stopped = false;
            }
        };
        self.current_music_state = music_state;
    }

    pub fn play_chunk(&mut self, chunk_state: ChunkState) {
        let chunk = &mut self.chunk_vec[chunk_state as usize];
        chunk.set_volume(self.volume);
        let _ = Channel::all().play(chunk, 0);
    }

    pub fn stop_music(&mut self) {
        if !self.music_stopped {
            Music::halt();
            self.music_stopped = true;
        }
    }

    pub fn pause_music(&mut self) {
        if Music::is_paused() {
            Music::resume();
            self.music_stopped = false;
        } else {
            Music::pause();
            self.music_stopped = true;
        }
    }
}

fn load_music<'a>(filename: &'a str) -> Music<'a> {
    let path = format!("files/sounds/{}.wav", filename);
    let error_info = format!("fail to load {}", path);
    let music = Music::from_file(path).expect(error_info.as_str());
    music
}

fn load_chunk(chunkname: &str) -> Chunk {
    let path = format!("files/sounds/{}.wav", chunkname);
    let error_info = format!("fail to load {}", path);
    let chunk = Chunk::from_file(path).expect(error_info.as_str());
    chunk
}
