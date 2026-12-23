use crate::enums::MapLevelDirection;

pub struct MapLevel {
    pub block_id: i32,
    pub y: i32,
    pub spawn_mushroom: bool,
    pub power_up: bool,
    pub spawn_star: bool,
    pub num_of_use: i32,
    block_animation: bool,
    y_direction: MapLevelDirection,
}

impl MapLevel {
    pub fn from(block_id: i32) -> Self {
        MapLevel {
            block_id,
            y: 0,
            spawn_mushroom: false,
            power_up: true,
            spawn_star: false,
            num_of_use: 0,
            block_animation: false,
            y_direction: MapLevelDirection::Top,
        }
    }

    pub fn start_block_animation(&mut self) {
        self.block_animation = true;
        self.y = 0;
        self.y_direction = MapLevelDirection::Top;
    }

    pub fn update_y(&mut self) -> i32 {
        if !self.block_animation {
            return self.y;
        }

        match self.y_direction {
            MapLevelDirection::Top => {
                if self.y < 10 {
                    self.y += if self.y < 5 { 2 } else { 1 };
                } else {
                    self.y_direction = MapLevelDirection::Bottom;
                }
            }
            _ => {
                if self.y > 0 {
                    self.y -= if self.y > 5 { 2 } else { 1 };
                } else {
                    self.block_animation = false;
                }
            }
        };

        self.y
    }

    pub fn set_block_id(&mut self, block_id: i32) {
        self.block_id = block_id;
    }

    pub fn set_spawn_mushroom(&mut self, val: bool) {
        self.spawn_mushroom = val;
    }

    pub fn set_power_up(&mut self, val: bool) {
        self.power_up = val;
    }

    pub fn set_num_of_use(&mut self, val: i32) {
        self.num_of_use = val;
    }

    pub fn set_spawn_star(&mut self, val: bool) {
        self.spawn_star = val;
    }
}
