use crate::point::Point;

pub fn chaikin_iteration(points: &Vec<Point>) -> Vec<Point> {
    if points.len() < 2 {
        return points.clone();
    }

    let mut new_points: Vec<Point> = Vec::new();

    new_points.push(points[0].clone());

    for pair in points.windows(2) {
        let p1 = &pair[0];
        let p2 = &pair[1];

        let q = Point {
            x: 0.75 * p1.x + 0.25 * p2.x,
            y: 0.75 * p1.y + 0.25 * p2.y,
        };

        let r = Point {
            x: 0.25 * p1.x + 0.75 * p2.x,
            y: 0.25 * p1.y + 0.75 * p2.y,
        };

        new_points.push(q);
        new_points.push(r);
    }

    new_points.push(points[points.len() - 1].clone());

    new_points
}
