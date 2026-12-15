### FILE: src/geofence.rs
```rust
use std::f64::consts::PI;
#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
const EARTH_RADIUS: f64 = 6_378_137.0;
fn deg2rad(deg: f64) -> f64 {
    deg / (180.0 / PI)
}
fn lat2y_m(lat: f64) -> f64 {
    (lat.to_radians() / 2.0 + PI / 4.0).tan().ln() * EARTH_RADIUS
}
fn lon2x_m(lon: f64) -> f64 {
    lon.to_radians() * EARTH_RADIUS
}
fn is_point_in_polygon(p: &Point, vertices: &[Point]) -> bool {
    let number_of_vertices = vertices.len();
    if number_of_vertices < 3 {
        return false;
    }
    let mut number_of_intersections = 0;
    let (mut x, mut y) = (p.x, p.y);
    for i in 0..number_of_vertices {
        let (x1, y1) = (vertices[i].x, vertices[i].y);
        let (x2, y2) = (vertices[(i + 1) % number_of_vertices].x, vertices[(i + 1) % number_of_vertices].y);
        if (y1 > y && y2 > y) || (y1 < y && y2 < y) {
            continue;
        } else {
            let s = x1 + (x2 - x1) * ((y - y1) / (y2 - y1));
            if s <= x {
                number_of_intersections += 1;
                if (x == x1 && y == y1) || (s == x1 && y == y1) {
                    number_of_intersections -= 1;
                }
            }
        }
    }
    number_of_intersections % 2 == 1
}
pub fn is_position_in_geofence(p: &Point, vertices: &[Point]) -> bool {
    let transformed_points: Vec<Point> = vertices.iter().map(|&vertex| Point {
        x: lon2x_m(vertex.x),
        y: lat2y_m(vertex.y),
    }).collect();
    let transformed_p = Point {
        x: lon2x_m(p.x),
        y: lat2y_m(p.y),
    };
    is_point_in_polygon(&transformed_p, &transformed_points)
}
```