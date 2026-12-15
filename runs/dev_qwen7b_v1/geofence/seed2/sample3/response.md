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
    (rad / 2.0 + PI / 4.0).tan().ln() * EARTH_RADIUS
}

fn lon2x_m(lon: f64) -> f64 {
    deg2rad(lon) * EARTH_RADIUS
}

fn is_point_in_polygon(p: &Point, vertices: &[Point]) -> bool {
    let mut intersections = 0;
    let (mut inside, x, y) = (false, p.x, p.y);

    if vertices.len() < 3 {
        return false;
    }

    for i in 0..vertices.len() {
        let (x1, y1) = (vertices[i].x, vertices[i].y);
        let (x2, y2) = (vertices[(i + 1) % vertices.len()].x, vertices[(i + 1) % vertices.len()].y);

        if (y1 > y && y2 > y) || (y1 < y && y2 < y) {
            // No intersection
            continue;
        } else {
            // Intersection of line segment from vertices and line segment from given point
            let s = x1 + (x2 - x1) * ((y - y1) / (y2 - y1));

            if s <= x {
                intersections += 1;
                if x == x1 && y == y1 {
                    // If the point is at the vertex, then we need to reduce one count
                    intersections -= 1;
                } else if s == x1 && y == y1 {
                    // If the intersection is at a vertex, then we need to reduce one count
                    intersections -= 1;
                }
            }
        }
    }

    intersections % 2 == 1
}

pub fn is_position_in_geofence(p: &Point, vertices: &[Point]) -> bool {
    let mut transformed_vertices = Vec::with_capacity(vertices.len());
    for vertex in vertices {
        transformed_vertices.push(Point {
            x: lon2x_m(vertex.x),
            y: lat2y_m(vertex.y),
        });
    }

    let transformed_p = Point {
        x: lon2x_m(p.x),
        y: lat2y_m(p.y),
    };

    is_point_in_polygon(&transformed_p, &transformed_vertices)
}
```