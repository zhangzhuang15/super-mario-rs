#[derive(Copy, Clone)]
pub enum DebrisState {
    Animation,
    Delete,
}

impl DebrisState {
    pub fn is_not_delete(&self) -> bool {
        match self {
            &DebrisState::Delete => false,
            _ => true,
        }
    }
}
