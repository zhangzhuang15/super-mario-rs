#[derive(Copy, Clone, PartialEq)]
pub enum PlatformState {
    /// 平台往下运动, 抵达最底部后，立即回到最高处，重新向下运动
    Bottom,
    /// 平台往上运动，抵达最高处后，立即回到最低处，重新向上运动
    Top,
    /// 平台从上向下，从下向上，来回运动
    TopBottom,
    RightLeft,
    Bonus,
    Falling,
    Seesaw,
    FallingSeesaw,
}
