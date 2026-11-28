use minifb::{Key, KeyRepeat, MouseButton, Window as NativeWindow, WindowOptions};
use raster::Image;

#[derive(Clone, Copy)]
pub enum Mode {
    Drawing,
    Animating,
}

pub struct Window {
    native: NativeWindow,
    pub image: Image,
    width: usize,
    height: usize,
}

impl Window {
    pub fn new() -> Self {
        const WIDTH: usize = 840;
        const HEIGHT: usize = 600;

        Self {
            native: NativeWindow::new("Chaikin", WIDTH, HEIGHT, WindowOptions::default())
                .expect("Unable to open window"),
            image: Image::blank(WIDTH as i32, HEIGHT as i32),
            width: WIDTH,
            height: HEIGHT,
        }
    }

    pub fn is_open(&self) -> bool {
        self.native.is_open() && !self.native.is_key_down(Key::Escape)
    }

    pub fn get_mouse_down(&self) -> bool {
        self.native.get_mouse_down(MouseButton::Left)
    }

    pub fn get_mouse_pos(&self, mode: minifb::MouseMode) -> Option<(f32, f32)> {
        self.native.get_mouse_pos(mode)
    }

    pub fn is_enter_pressed(&self) -> bool {
        self.native.is_key_pressed(Key::Enter, KeyRepeat::No)
    }

    pub fn clear_image(&mut self) {
        self.image.bytes.fill(0);
    }

    pub fn update(&mut self) -> Result<(), minifb::Error> {
        let buffer = self.image.bytes
            .chunks_exact(4)
            .map(|pixel| {
                0xff000000
                    | ((pixel[0] as u32) << 16)
                    | ((pixel[1] as u32) << 8)
                    | pixel[2] as u32
            })
            .collect::<Vec<_>>();

        self.native.update_with_buffer(&buffer, self.width, self.height)
    }
}
