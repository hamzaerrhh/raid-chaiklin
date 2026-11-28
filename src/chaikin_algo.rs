#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl From<&crate::geometrical_shapes::Point> for Point {
    fn from(point: &crate::geometrical_shapes::Point) -> Self {
        Self {
            x: point.0 as f64,
            y: point.1 as f64,
        }
    }
}

pub fn chaikin_step(points: &[Point]) -> Vec<Point> {
    if points.len() < 2 {
        return points.to_vec();
    }

    points
        .windows(2)
        .flat_map(|pair| {
            let start = pair[0];
            let end = pair[1];
            [
                Point {
                    x: 0.75 * start.x + 0.25 * end.x,
                    y: 0.75 * start.y + 0.25 * end.y,
                },
                Point {
                    x: 0.25 * start.x + 0.75 * end.x,
                    y: 0.25 * start.y + 0.75 * end.y,
                },
            ]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Point, chaikin_step};

    #[test]
    fn cuts_each_segment_at_quarter_and_three_quarters() {
        let result = chaikin_step(&[
            Point { x: 0.0, y: 0.0 },
            Point { x: 8.0, y: 4.0 },
            Point { x: 16.0, y: 0.0 },
        ]);

        assert_eq!(
            result,
            vec![
                Point { x: 2.0, y: 1.0 },
                Point { x: 6.0, y: 3.0 },
                Point { x: 10.0, y: 3.0 },
                Point { x: 14.0, y: 1.0 },
            ]
        );
    }

    #[test]
    fn open_curve_point_count_is_twice_the_number_of_segments() {
        let points = (0..5).map(|x| Point { x: x as f64, y: 0.0 }).collect::<Vec<_>>();
        assert_eq!(chaikin_step(&points).len(), 2 * points.len() - 2);
    }

    #[test]
    fn empty_and_single_point_inputs_are_unchanged() {
        assert!(chaikin_step(&[]).is_empty());

        let point = Point { x: 3.0, y: 9.0 };
        assert_eq!(chaikin_step(&[point]), vec![point]);
    }

    #[test]
    fn two_point_input_does_not_panic() {
        assert_eq!(
            chaikin_step(&[Point { x: 0.0, y: 0.0 }, Point { x: 8.0, y: 4.0 }]),
            vec![Point { x: 2.0, y: 1.0 }, Point { x: 6.0, y: 3.0 }]
        );
    }
}
