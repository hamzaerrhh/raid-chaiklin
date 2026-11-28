#[cfg(test)]
mod tests {
    use super::super::chaikin::chaikin_iteration;
    use super::super::drawing::Point;

    fn approximately_equal(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.0001
    }

    #[test]
    fn chaikin_calculates_quarter_and_three_quarter_points() {
        let points = vec![
            Point { x: 0.0, y: 0.0 },
            Point { x: 10.0, y: 0.0 },
            Point { x: 10.0, y: 10.0 },
        ];

        let result = chaikin_iteration(&points);

        assert_eq!(result.len(), 4);
        assert!(approximately_equal(result[1].x, 7.5));
        assert!(approximately_equal(result[1].y, 0.0));
        assert!(approximately_equal(result[2].x, 10.0));
        assert!(approximately_equal(result[2].y, 2.5));
    }

    #[test]
    fn chaikin_grows_open_curve_point_count() {
        let points = vec![
            Point { x: 0.0, y: 0.0 },
            Point { x: 10.0, y: 0.0 },
            Point { x: 10.0, y: 10.0 },
            Point { x: 0.0, y: 10.0 },
        ];

        let result = chaikin_iteration(&points);

        assert_eq!(result.len(), 2 * points.len() - 2);
    }

    #[test]
    fn chaikin_handles_empty_points() {
        let points: Vec<Point> = vec![];
        assert!(chaikin_iteration(&points).is_empty());
    }

    #[test]
    fn chaikin_handles_single_point() {
        let points = vec![Point { x: 4.0, y: 8.0 }];
        let result = chaikin_iteration(&points);

        assert_eq!(result.len(), 1);
        assert!(approximately_equal(result[0].x, 4.0));
        assert!(approximately_equal(result[0].y, 8.0));
    }

    #[test]
    fn chaikin_handles_two_points_as_line() {
        let points = vec![
            Point { x: 0.0, y: 0.0 },
            Point { x: 10.0, y: 10.0 },
        ];

        let result = chaikin_iteration(&points);

        assert_eq!(result.len(), 2);
        assert!(approximately_equal(result[0].x, 0.0));
        assert!(approximately_equal(result[0].y, 0.0));
        assert!(approximately_equal(result[1].x, 10.0));
        assert!(approximately_equal(result[1].y, 10.0));
    }
}