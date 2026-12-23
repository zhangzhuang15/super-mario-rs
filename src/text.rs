use sdl2::{
    rect::Rect,
    render::{Canvas, TextureCreator},
    video::{Window, WindowContext},
};

use crate::{cfg::GAME_WIDTH, cimg::CIMG};

pub struct Text<'a> {
    font: Option<CIMG<'a>>,
    r_crop: Rect,
    r_rect: Rect,
    font_size: i32,
    extra_left: i32,
    next_extra_left: i32,
}

impl<'a> Default for Text<'a> {
    fn default() -> Self {
        Text {
            font: None,
            r_crop: Rect::new(0, 0, 8, 8),
            r_rect: Rect::new(0, 0, 16, 16),
            font_size: 16,
            extra_left: 0,
            next_extra_left: 0,
        }
    }
}

impl<'a> Text<'a> {
    pub fn set_font(
        &mut self,
        creator: &'a TextureCreator<WindowContext>,
        framename: impl Into<String>,
    ) {
        self.font.replace(CIMG::from(framename.into(), creator));
    }

    pub fn draw(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: String,
        x: i32,
        y: i32,
        font_size: i32,
    ) {
        self.font_size = font_size;
        self.next_extra_left = 0;
        self.extra_left = 0;

        for (i, target_char) in text.bytes().enumerate() {
            self.r_crop.x = self.get_pos(target_char as i32);
            self.r_rect.x = x + font_size * i as i32 - self.extra_left;
            self.r_rect.y = y;
            self.r_rect.w = font_size;
            self.r_rect.h = font_size;
            self.extra_left += self.next_extra_left;
            self.next_extra_left = 0;

            if let Some(font) = self.font.as_mut() {
                font.draw_rect(canvas, self.r_crop, self.r_rect);
            }
        }
    }

    pub fn draw_with_default_font_size(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: impl Into<String>,
        x: i32,
        y: i32,
    ) {
        self.draw(canvas, text.into(), x, y, 16);
    }

    pub fn draw_with_rgb(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: impl Into<String>,
        x: i32,
        y: i32,
        font_size: i32,
        rgb: (i32, i32, i32),
    ) {
        self.font_size = font_size;
        self.next_extra_left = 0;
        self.extra_left = 0;

        for (i, target_char) in text.into().bytes().enumerate() {
            self.r_crop.x = self.get_pos(target_char as i32);
            self.r_rect.x = x + self.font_size * i as i32 - self.extra_left;
            self.r_rect.y = y;
            self.r_rect.w = font_size;
            self.r_rect.h = font_size;
            self.extra_left += self.next_extra_left;
            self.next_extra_left = 0;

            if let Some(font) = self.font.as_mut() {
                font.img
                    .set_color_mod(rgb.0 as u8, rgb.1 as u8, rgb.2 as u8);
                font.draw_rect(canvas, self.r_crop, self.r_rect);
                font.img.set_color_mod(255, 255, 255);
            }
        }
    }

    pub fn draw_center_x(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: String,
        y: i32,
        font_size: i32,
        rgb: (i32, i32, i32),
    ) {
        let x = (GAME_WIDTH as i32) / 2 - self.get_text_width(text.clone(), font_size) / 2;
        self.draw_with_rgb(canvas, text, x, y, font_size, rgb);
    }

    pub fn draw_center_x_with_default_config(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: impl Into<String>,
        y: i32,
    ) {
        self.draw_center_x(canvas, text.into(), y, 16, (255, 255, 255));
    }

    pub fn draw_with_size(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: String,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) {
        for (i, target_char) in text.bytes().enumerate() {
            self.r_crop.x = self.get_pos(target_char as i32);
            self.r_rect.x = x + width * i as i32 - self.extra_left;
            self.r_rect.y = y;
            self.r_rect.w = width;
            self.r_rect.h = height;

            if let Some(font) = self.font.as_mut() {
                font.draw_rect(canvas, self.r_crop, self.r_rect);
            }
        }
    }

    pub fn draw_ws(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: String,
        x: i32,
        y: i32,
        font_size: i32,
    ) {
        self.font_size = font_size;
        self.next_extra_left = 0;
        self.extra_left = 0;

        for (i, target_char) in text.bytes().enumerate() {
            self.r_crop.x = self.get_pos(target_char as i32);
            self.r_rect.x = x + font_size * i as i32 - self.extra_left - 1;
            self.r_rect.y = y + 1;
            self.r_rect.w = font_size;
            self.r_rect.h = font_size;

            let rect = {
                let mut r = self.r_rect.clone();
                r.x = x + font_size * i as i32 - self.extra_left + 1;
                r.y = y - 1;
                r
            };

            if let Some(font) = self.font.as_mut() {
                font.img.set_color_mod(0, 0, 0);
                font.draw_rect(canvas, self.r_crop, self.r_rect);
                font.img.set_color_mod(255, 255, 255);
                font.draw_rect(canvas, self.r_crop, rect);
            }

            self.extra_left += self.next_extra_left;
            self.next_extra_left = 0;
        }
    }

    pub fn draw_ws_with_default_font_size(
        &mut self,
        canvas: &mut Canvas<Window>,
        text: impl Into<String>,
        x: i32,
        y: i32,
    ) {
        self.draw_ws(canvas, text.into(), x, y, 16);
    }

    pub fn get_text_width(&mut self, text: String, font_size: i32) -> i32 {
        let mut output = (text.len() as i32) * font_size;
        self.next_extra_left = 0;

        for target_char in text.bytes() {
            self.check_extra(target_char as i32);
        }

        output -= self.next_extra_left;
        output
    }

    pub fn get_text_width_by_default_font_size(&mut self, text: String) -> i32 {
        return self.get_text_width(text, 16);
    }

    pub fn get_pos(&mut self, target_char: i32) -> i32 {
        if target_char >= 43 && target_char < 91 {
            self.check_extra(target_char);
            return (target_char - 43) * self.r_crop.w + self.r_crop.w;
        }

        if target_char >= 118 && target_char < 123 {
            return (target_char - 70) * self.r_crop.w + self.r_crop.w;
        }

        0
    }

    fn check_extra(&mut self, target_char: i32) {
        match target_char {
            44 | 46 | 58 | 59 => {
                self.next_extra_left += 4 * self.font_size / self.r_rect.w;
            }
            _ => {}
        };
    }
}
