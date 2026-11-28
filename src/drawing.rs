use macroquad::prelude::*;
use crate::point::*;

pub fn draw_circle_point(points: &Vec<Point>) {
    for point in points {
        draw_circle(point.x, point.y, 3.0, WHITE);
    }    
}

pub fn  draw_line_points(points: &Vec<Point>) {
   
    for i in 0..points.len(){
        
        if i + 1 < points.len()  {
            draw_line(points[i+1].x, points[i+1].y, 
        points[i].x, points[i].y, 0.5, PINK);
        }
    }
}
