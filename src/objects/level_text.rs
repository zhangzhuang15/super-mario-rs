pub struct LevelText {
    pub xy: (i32, i32),
    pub text: String,
}

impl LevelText {
    pub fn from(xy: (i32, i32), text: String) -> Self {
        LevelText { xy, text }
    }

    pub fn set_text(&mut self, text: String) {
        self.text = text;
    }
}
