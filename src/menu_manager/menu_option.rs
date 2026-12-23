pub struct MenuOption {
    pub text: String,
    pub xy: (i32, i32),
}

impl MenuOption {
    pub fn from(text: impl Into<String>, x: i32, y: i32) -> Self {
        MenuOption {
            text: text.into(),
            xy: (x, y),
        }
    }

    pub fn set_text(&mut self, text: String) {
        self.text = text;
    }
}
