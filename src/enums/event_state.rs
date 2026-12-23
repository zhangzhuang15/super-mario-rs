#[derive(Copy, Clone)]
pub enum EventState {
    Old,
    New,
}

#[derive(Copy, Clone)]
pub enum AnimationType {
    TOP,
    RIGHT,
    RIGHTEND,
    BOT,
    LEFT,
    BOTRIGHTEND,
    ENDBOT1,
    ENDBOT2,
    ENDPOINTS,
    DEATHNOTHING,
    DEATHTOP,
    DEATHBOT,
    NOTHING,
    PLAYPIPERIGHT,
    PLAYPIPETOP,
    LOADINGMENU,
    GAMEOVER,
    BOSSEND1,
    BOSSEND2,
    BOSSEND3,
    BOSSEND4,
    BOTRIGHTBOSS,
    BOSSTEXT1,
    BOSSTEXT2,
    ENDGAMEBOSSTEXT1,
    ENDGAMEBOSSTEXT2,
    MARIOSPRITE1,
    VINE1,
    VINE2,
    VINESPAWN,
}

#[derive(Copy, Clone)]
pub enum EventType {
    Normal,
    End,
    BossEnd,
}
