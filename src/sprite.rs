use crate::cimg::CIMG;
use sdl2::{TimerSubsystem, render::TextureCreator, video::WindowContext};

/// Sprite表示一个精灵，可以是超级玛丽，也可以是旗杆，也可以是🍄怪，
/// 因为精灵是运动的，运动起来的精灵实际上就是多个图片的组合，以超级
/// 玛丽为例，超级玛丽跑起来，就是依次展示站立图、迈左脚图、站立图、
/// 迈右脚图、站立图，快速播放并给图片施加位移，就形成了超级玛丽跑步
/// 的效果。
///
/// frame_img_vec 存储的就是每个动作的静态图
///
/// delay存储的就是每个动作的静态图应该在屏幕上待多少时间
///
/// current_frame就是当前展示的第几个静态图
///
/// end_frame就是最后一个静态图是第几个静态图
pub struct Sprite<'a> {
    /// 精灵的静态图合集
    frame_img_vec: Vec<CIMG<'a>>,
    /// 每一张静态图需要保持多少tick
    delay: Vec<u32>,
    /// 精灵是否需要翻转
    rotate: bool,
    /// 当前展示的是第几张静态图
    current_frame: i32,
    /// 最后一张静态图是第几张
    end_frame: i32,
    /// 当前展示的静态图是在多少ticks的时候，才开始
    /// 展示到屏幕
    time_passed: u64,
}

impl<'a> Sprite<'a> {
    pub fn from<T: ToString>(
        creator: &'a TextureCreator<WindowContext>,
        frame_name_vec: Vec<T>,
        delay: Vec<u32>,
        rotate: bool,
    ) -> Self {
        let sprite = Sprite {
            rotate,
            delay,
            time_passed: 0,
            current_frame: 0,
            end_frame: (frame_name_vec.len() - 1) as i32,

            frame_img_vec: frame_name_vec
                .iter()
                .map(|frame_name| CIMG::from(frame_name.to_string(), creator))
                .collect(),
        };

        sprite
    }

    pub fn update(&mut self, time_system: &TimerSubsystem) {
        let current = time_system.ticks();
        let current_frame = self.current_frame as u32;
        let time_passed = self.time_passed as u32;
        let end_frame = self.end_frame as u32;

        // 自从当前帧的图片被渲染后，已经持续展示足够的时间了，加载下一帧图片
        if current - self.delay[current_frame as usize] > time_passed {
            self.time_passed = time_system.ticks() as u64;

            if current_frame == end_frame {
                self.current_frame = 0;
            } else {
                self.current_frame += 1;
            }
        }
    }

    pub fn get_current_texture(&mut self) -> &mut CIMG<'a> {
        &mut self.frame_img_vec[self.current_frame as usize]
    }

    pub fn get_texture_by_id(&mut self, id: i32) -> &mut CIMG<'a> {
        &mut self.frame_img_vec[id as usize]
    }
}
