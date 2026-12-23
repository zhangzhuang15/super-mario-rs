use sdl2::{render::Canvas, video::Window};

use crate::sprite::Sprite;

pub struct Block<'a> {
    pub block_id: i32,
    pub collision: bool,
    pub death: bool,
    pub using: bool,
    pub visible: bool,

    sprite: Sprite<'a>,
}

impl<'a> Block<'a> {
    pub fn from<'b: 'a>(
        block_id: i32,
        collision: bool,
        death: bool,
        using: bool,
        visible: bool,
        sprite: Sprite<'b>,
    ) -> Self {
        Block {
            block_id,
            collision,
            death,
            using,
            visible,
            sprite,
        }
    }

    pub fn draw(&mut self, canvas: &mut Canvas<Window>, x_offset: i32, y_offset: i32) {
        self.sprite
            .get_current_texture()
            .draw_with_offset(canvas, x_offset, y_offset);
    }

    pub fn draw_with_rotate(
        &mut self,
        canvas: &mut Canvas<Window>,
        x_offset: i32,
        y_offset: i32,
        rotate: bool,
    ) {
        self.sprite
            .get_current_texture()
            .draw_with_offset_rotate(canvas, x_offset, y_offset, rotate);
    }

    pub fn set_block_id(&mut self, block_id: i32) {
        self.block_id = block_id;
    }

    pub fn borrow_sprite(&self) -> &Sprite<'a> {
        &self.sprite
    }

    pub fn borrow_sprite_mut(&mut self) -> &mut Sprite<'a> {
        &mut self.sprite
    }
}
