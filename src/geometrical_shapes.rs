use raster::{Color, Image};

pub struct Point(pub i32, pub i32);

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self(x, y)
    }
}

pub trait Drawable {
    fn draw(&self, image: &mut Image);
}

pub struct Line<'a> {
    start: &'a Point,
    end: &'a Point,
    color: &'a Color,
}

impl<'a> Line<'a> {
    pub fn new(start: &'a Point, end: &'a Point, color: &'a Color) -> Self {
        Self { start, end, color }
    }
}

impl Drawable for Line<'_> {
    fn draw(&self, image: &mut Image) {
        let (mut x0, mut y0) = (self.start.0, self.start.1);
        let (x1, y1) = (self.end.0, self.end.1);
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;

        loop {
            display_pixel(image, x0, y0, self.color);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let twice_error = 2 * error;
            if twice_error >= dy {
                error += dy;
                x0 += sx;
            }
            if twice_error <= dx {
                error += dx;
                y0 += sy;
            }
        }
    }
}

pub struct Circle {
    center_x: i32,
    center_y: i32,
    radius: i32,
    color: Color,
}

impl Circle {
    pub fn new(x: i32, y: i32, radius: i32, color: Color) -> Self {
        Self {
            center_x: x,
            center_y: y,
            radius,
            color,
        }
    }
}

impl Drawable for Circle {
    fn draw(&self, image: &mut Image) {
        let radius_squared = self.radius * self.radius;
        for x in -self.radius..=self.radius {
            for y in -self.radius..=self.radius {
                if x * x + y * y <= radius_squared {
                    display_pixel(
                        image,
                        self.center_x + x,
                        self.center_y + y,
                        &self.color,
                    );
                }
            }
        }
    }
}

fn display_pixel(image: &mut Image, x: i32, y: i32, color: &Color) {
    if x >= 0 && x < image.width && y >= 0 && y < image.height {
        image.set_pixel(x, y, color.clone()).expect("pixel is within image bounds");
    }
}
