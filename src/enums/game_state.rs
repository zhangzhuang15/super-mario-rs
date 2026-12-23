#[derive(Copy, Clone)]
pub enum GameState {
    /// 主菜单
    MainMenu,
    /// 游戏加载中
    GameLoading,
    /// 游戏进行中
    Game,
    /// 关于游戏
    About,
    /// 游戏选项设定
    Options,
    /// 游戏暂停
    Pause,
}

impl GameState {
    pub fn is_game(&self) -> bool {
        match self {
            &GameState::Game => true,
            _ => false,
        }
    }
}

#[derive(Copy, Clone)]
pub enum LoadingState {
    Loading,
    GameOver,
}
