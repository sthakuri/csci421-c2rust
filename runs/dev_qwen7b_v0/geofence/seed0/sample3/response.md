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
    let rad = deg2rad(lat);
    (rad.tan() / 2.0 + PI / 4.0).ln() * EARTH_RADIUS
}

fn lon2x_m(lon: f64) -> f64 {
    deg2rad(lon) * EARTH_RADIUS
}

fn is_point_in_polygon(p: &Point, vertices: &[Point]) -> bool {
    let number_of_intersections = vertices.iter().enumerate().fold(0, |acc, (i, v)| {
        let next_i = (i + 1) % vertices.len();
        let v1 = &vertices[i];
        let v2 = &vertices[next_i];

        let y_crossing = (v1.y > p.y) != (v2.y > p.y);
        let x_intersection = if y_crossing {
            let slope = (v2.x - v1.x) / (v2.y - v1.y);
            slope * (p.y - v1.y) + v1.x
        } else {
            v1.x
        };

        acc + if x_intersection > p.x { 1 } else { 0 }
    });

    number_of_intersections % 2 == 1
}

pub fn is_position_in_geofence(p: &Point, vertices: &[Point]) -> bool {
    let mut xy: Vec<Point> = vertices.iter().map(|&v| Point { x: lon2x_m(v.x), y: lat2y_m(v.y) }).collect();
    let p_m = Point { x: lon2x_m(p.x), y: lat2y_m(p.y) };
    is_point_in_polygon(&p_m, &xy)
}
```