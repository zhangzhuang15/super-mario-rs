use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture, TextureCreator, TextureQuery};
use sdl2::surface::Surface;
use sdl2::video::{Window, WindowContext};

pub struct CIMG<'a> {
    pub img: Texture<'a>,
    pub rect: Rect,
}

impl<'a> CIMG<'a> {
    pub fn from(frame_name: String, creator: &'a TextureCreator<WindowContext>) -> Self {
        let texture = {
            let file_name = format!("files/images/{}.bmp", frame_name);
            let error_info = format!("fail to load bmp from {}", file_name);
            let mut surface = Surface::load_bmp(file_name).expect(error_info.as_str());
            surface
                .set_color_key(true, (255, 0, 255).into())
                .expect("fail to set color key for surface");

            surface
                .as_texture(creator)
                .expect("fail to create texture from surface")
        };

        let TextureQuery { width, height, .. } = texture.query();
        let rect = Rect::new(0, 0, width, height);

        CIMG { img: texture, rect }
    }

    pub fn draw_with_offset(&mut self, canvas: &mut Canvas<Window>, x_offset: i32, y_offset: i32) {
        self.rect.set_x(x_offset);
        self.rect.set_y(y_offset);
        let _ = canvas.copy(&self.img, None, self.rect);
    }

    pub fn draw_with_offset_rotate(
        &mut self,
        canvas: &mut Canvas<Window>,
        x_offset: i32,
        y_offset: i32,
        rotate: bool,
    ) {
        self.rect.set_x(x_offset);
        self.rect.set_y(y_offset);

        match rotate {
            true => {
                let _ = canvas.copy_ex(&self.img, None, self.rect, 180.0, None, false, true);
            }
            false => {
                let _ = canvas.copy(&self.img, None, self.rect);
            }
        };
    }

    /// 图片上下翻折后，绘制到窗口
    pub fn draw_vert(&mut self, canvas: &mut Canvas<Window>, x_offset: i32, y_offset: i32) {
        self.rect.set_x(x_offset);
        self.rect.set_y(y_offset);
        let _ = canvas.copy_ex(&self.img, None, self.rect, 180.0, None, true, false);
    }

    pub fn draw_rect(&mut self, canvas: &mut Canvas<Window>, src: Rect, dst: Rect) {
        let _ = canvas.copy(&self.img, src, dst);
    }
}
