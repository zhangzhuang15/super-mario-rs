#[derive(Copy, Clone)]
pub enum Direction {
    /// 向左移动
    Left,
    /// 向右移动
    Right,
    /// 向上移动
    Top,
    /// 向下移动
    Bottom,
}

#[derive(Copy, Clone)]
pub enum MapLevelDirection {
    Top,
    Bottom,
}

#[derive(Copy, Clone)]
pub enum MenuOptionDirection {
    /// 菜单高亮项往上走
    Up,
    /// 菜单高亮项往下走
    Down,
}

impl Direction {
    pub fn is_left(&self) -> bool {
        match self {
            &Direction::Left => true,
            _ => false,
        }
    }

    pub fn is_right(&self) -> bool {
        match self {
            &Direction::Right => true,
            _ => false,
        }
    }
}
