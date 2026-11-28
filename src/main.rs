mod chaikin_algo;
mod display;
mod geometrical_shapes;

use std::time::{Duration, Instant};

use chaikin_algo::{Point as CurvePoint, chaikin_step};
use display::{Mode, Window};
use geometrical_shapes::{Circle, Drawable, Line, Point};
use minifb::MouseMode;
use raster::Color;

const ANIMATION_STEPS: u8 = 7;
const FRAME_INTERVAL: Duration = Duration::from_millis(700);

fn main() {
    let mut window = Window::new();
    let mut points = Vec::new();
    let mut curve = Vec::new();
    let mut step = 0;
    let mut mode = Mode::Drawing;
    let mut last_step = Instant::now();
    let mut previous_mouse_down = false;
    let point_color = Color::rgb(220, 220, 220);
    let curve_color = Color::rgb(90, 190, 255);

    while window.is_open() {
        let mouse_down = window.get_mouse_down();
        window.clear_image();

        if matches!(mode, Mode::Drawing) {
            if mouse_down && !previous_mouse_down {
                if let Some((x, y)) = window.get_mouse_pos(MouseMode::Clamp) {
                    points.push(Point::new(x.round() as i32, y.round() as i32));
                }
            }

            if points.len() > 2 && window.is_enter_pressed() {
                curve = points.iter().map(CurvePoint::from).collect();
                step = 0;
                last_step = Instant::now();
                mode = Mode::Animating;
            }
        } else if last_step.elapsed() >= FRAME_INTERVAL {
            if step == ANIMATION_STEPS {
                curve = points.iter().map(CurvePoint::from).collect();
                step = 0;
            } else {
                curve = chaikin_step(&curve);
                step += 1;
            }
            last_step = Instant::now();
        }

        match mode {
            Mode::Drawing => draw_control_polyline(&mut window, &points, &curve_color),
            Mode::Animating => draw_curve(&mut window, &curve, &curve_color),
        }
        for point in &points {
            Circle::new(point.0, point.1, 3, point_color.clone()).draw(&mut window.image);
        }

        previous_mouse_down = mouse_down;
        window.update().expect("Failed to update window");
    }
}

fn draw_control_polyline(window: &mut Window, points: &[Point], color: &Color) {
    for pair in points.windows(2) {
        Line::new(&pair[0], &pair[1], color).draw(&mut window.image);
    }
}

fn draw_curve(window: &mut Window, points: &[CurvePoint], color: &Color) {
    for pair in points.windows(2) {
        let start = Point::new(pair[0].x.round() as i32, pair[0].y.round() as i32);
        let end = Point::new(pair[1].x.round() as i32, pair[1].y.round() as i32);
        Line::new(&start, &end, color).draw(&mut window.image);
    }
}
