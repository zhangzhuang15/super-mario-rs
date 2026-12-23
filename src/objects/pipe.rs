use crate::{enums::PipeState, map::Map, player::Player};

pub struct Pipe {
    left_block_xy: (i32, i32),
    right_block_xy: (i32, i32),
    new_player_xy: (i32, i32),

    new_move_map: bool,
    new_under_water: bool,
    new_current_level: i32,
    new_level_type: i32,

    delay: i32,
    speed: i32,
    state: PipeState,
}

impl Pipe {
    pub fn from(
        state: PipeState,
        left_block_xy: (i32, i32),
        right_block_xy: (i32, i32),
        new_player_xy: (i32, i32),
        new_current_level: i32,
        new_level_type: i32,
        new_move_map: bool,
        delay: i32,
        speed: i32,
        new_under_water: bool,
    ) -> Self {
        Pipe {
            state,
            left_block_xy,
            right_block_xy,
            new_current_level,
            new_level_type,
            new_move_map,
            new_player_xy,
            new_under_water,
            delay,
            speed,
        }
    }

    pub fn check_use(&self, map: &Map, player: &Player) {
        match self.state {
            PipeState::Vertical | PipeState::VerticalToHorizontal => {
                let player_is_squat = player.squat;
                let condition_2 =
                    -(map.x as i32) + (player.x as i32) >= self.left_block_xy.0 * 32 + 4;
                let condition_3 = -(map.x as i32) + (player.x as i32) + player.hit_box_x()
                    < (self.right_block_xy.0 + 1) * 32 - 4;
                if player_is_squat && condition_2 && condition_3 {
                    self.set_event();
                }
            }
            _ => {
                let player_not_squat = !player.squat;
                let x = player.x as i32 - map.x as i32 + player.hit_box_x() / 2 + 2;
                let condition_1 = map.get_block_id_x(x) == self.right_block_xy.0 - 1;
                let y = player.y as i32 + player.hit_box_y() + 2;
                let condition_2 = map.get_block_id_y(y) == self.right_block_xy.1 - 1;

                if player_not_squat && condition_1 && condition_2 {
                    self.set_event();
                }
            }
        }
    }

    pub fn set_event(&self) {}
}

impl Default for Pipe {
    fn default() -> Self {
        Self {
            left_block_xy: (0, 0),
            right_block_xy: (0, 0),
            new_player_xy: (0, 0),
            new_move_map: false,
            new_under_water: false,
            new_current_level: 0,
            new_level_type: 0,
            delay: 0,
            speed: 0,
            state: PipeState::HorizontalToVertical,
        }
    }
}
