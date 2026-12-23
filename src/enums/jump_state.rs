#[derive(Copy, Clone)]
pub enum JumpState {
    /// 没有跳，保持不动
    Stay,
    /// 往上跳起，踩到弹簧，踩到怪物，往上游
    Up,
    /// 往下落，达到最大高度，触底落地，往下潜
    Down,
}

impl JumpState {
    pub fn is_down(&self) -> bool {
        match self {
            &JumpState::Down => true,
            _ => false,
        }
    }

    pub fn is_stay(&self) -> bool {
        match self {
            &JumpState::Stay => true,
            _ => false,
        }
    }

    pub fn is_up(&self) -> bool {
        match self {
            &JumpState::Up => true,
            _ => false,
        }
    }
}
