//! Draws mirroring balls on a chequered floor, by following the light from the eye back to its source.

use std::f64::consts::TAU;
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy)]
struct Vector {
    x: f64,
    y: f64,
    z: f64,
}

fn vector(x: f64, y: f64, z: f64) -> Vector {
    Vector { x, y, z }
}

impl Add for Vector {
    type Output = Vector;
    fn add(self, other: Vector) -> Vector {
        vector(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for Vector {
    type Output = Vector;
    fn sub(self, other: Vector) -> Vector {
        vector(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f64> for Vector {
    type Output = Vector;
    fn mul(self, factor: f64) -> Vector {
        vector(self.x * factor, self.y * factor, self.z * factor)
    }
}

impl Vector {
    fn dot(self, other: Vector) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    fn unit(self) -> Vector {
        self * (1.0 / self.dot(self).sqrt())
    }

    fn mirrored(self, normal: Vector) -> Vector {
        self - normal * (2.0 * self.dot(normal))
    }
}

struct Ray {
    origin: Vector,
    direction: Vector,
}

impl Ray {
    fn at(&self, distance: f64) -> Vector {
        self.origin + self.direction * distance
    }
}

trait Shape {
    fn mirror(&self) -> f64;
    /// How far a ray goes until it hits the shape.
    fn distance(&self, ray: &Ray) -> Option<f64>;
    fn normal(&self, point: Vector) -> Vector;
    fn color(&self, point: Vector) -> Vector;
}

struct Ball {
    center: Vector,
    radius: f64,
    color: Vector,
    mirror: f64,
}

impl Shape for Ball {
    fn mirror(&self) -> f64 {
        self.mirror
    }

    fn distance(&self, ray: &Ray) -> Option<f64> {
        let offset = ray.origin - self.center;
        let half = offset.dot(ray.direction);
        let rest = half * half - offset.dot(offset) + self.radius * self.radius;
        if rest < 0.0 {
            return None;
        }
        let root = rest.sqrt();
        [-half - root, -half + root].into_iter().find(|&distance| distance > 0.0001)
    }

    fn normal(&self, point: Vector) -> Vector {
        (point - self.center) * (1.0 / self.radius)
    }

    fn color(&self, _: Vector) -> Vector {
        self.color
    }
}

struct Floor {
    height: f64,
    light: Vector,
    dark: Vector,
    mirror: f64,
}

impl Shape for Floor {
    fn mirror(&self) -> f64 {
        self.mirror
    }

    fn distance(&self, ray: &Ray) -> Option<f64> {
        if ray.direction.y > -0.0001 {
            return None;
        }
        Some((self.height - ray.origin.y) / ray.direction.y).filter(|&distance| distance > 0.0001)
    }

    fn normal(&self, _: Vector) -> Vector {
        vector(0.0, 1.0, 0.0)
    }

    fn color(&self, point: Vector) -> Vector {
        if (point.x.floor() as i64 + point.z.floor() as i64) % 2 == 0 { self.light } else { self.dark }
    }
}

struct Scene {
    shapes: Vec<Box<dyn Shape>>,
    lamp: Vector,
    rays: i64,
}

impl Scene {
    fn nearest(&mut self, ray: &Ray) -> Option<(usize, f64)> {
        self.rays += 1;
        let mut best: Option<(usize, f64)> = None;
        for (i, shape) in self.shapes.iter().enumerate() {
            if let Some(distance) = shape.distance(ray)
                && best.is_none_or(|(_, nearest)| distance < nearest)
            {
                best = Some((i, distance));
            }
        }
        best
    }

    /// The light that comes back along a ray.
    fn color(&mut self, ray: &Ray, bounces: i64) -> Vector {
        let Some((index, distance)) = self.nearest(ray) else {
            return vector(0.1, 0.2, 0.4) * (1.0 - ray.direction.y.max(0.0));
        };
        let point = ray.at(distance);
        let normal = self.shapes[index].normal(point);
        let to_lamp = self.lamp - point;
        let lamp = Ray { origin: point, direction: to_lamp.unit() };
        let mut brightness = 0.15;
        let mut gloss = 0.0;
        if self.nearest(&lamp).is_none_or(|(_, distance)| distance * distance > to_lamp.dot(to_lamp)) {
            brightness += 0.85 * normal.dot(lamp.direction).max(0.0);
            gloss = lamp.direction.mirrored(normal).dot(ray.direction).max(0.0).powf(40.0);
        }
        let shape = &self.shapes[index];
        let mirror = shape.mirror();
        let result = shape.color(point) * brightness + vector(gloss, gloss, gloss);
        if bounces == 0 || mirror <= 0.0 {
            return result;
        }
        let reflected = self.color(&Ray { origin: point, direction: ray.direction.mirrored(normal) }, bounces - 1);
        result * (1.0 - mirror) + reflected * mirror
    }
}

fn level(value: f64) -> i64 {
    (value.min(1.0) * 255.0) as i64
}

fn main() {
    let (light, dark) = (vector(0.9, 0.9, 0.85), vector(0.2, 0.25, 0.3));
    let mut shapes: Vec<Box<dyn Shape>> = vec![Box::new(Floor { height: -1.0, light, dark, mirror: 0.2 })];
    for i in 0..7 {
        let i = i as f64;
        let angle = i * TAU / 7.0;
        let center = vector(2.2 * angle.cos(), -0.4 + 0.1 * i, 6.0 + 2.2 * angle.sin());
        let color = vector(0.3 + 0.1 * i, 0.9 - 0.1 * i, 0.5);
        shapes.push(Box::new(Ball { center, radius: 0.6, color, mirror: 0.3 }));
    }
    let white = vector(0.9, 0.9, 0.9);
    shapes.push(Box::new(Ball { center: vector(0.0, 0.3, 6.0), radius: 1.2, color: white, mirror: 0.7 }));
    let mut scene = Scene { shapes, lamp: vector(-6.0, 9.0, -2.0), rays: 0 };
    let (width, height) = (630, 360);
    let eye = vector(0.0, 1.0, -1.0);
    let mut checksum = 0;
    for row in 0..height {
        let mut line = String::new();
        for column in 0..width {
            let x = (column as f64 + 0.5 - width as f64 / 2.0) / height as f64;
            let y = (height as f64 / 2.0 - row as f64 - 0.5) / height as f64;
            let color = scene.color(&Ray { origin: eye, direction: vector(x, y - 0.1, 1.0).unit() }, 3);
            let (red, green, blue) = (level(color.x), level(color.y), level(color.z));
            checksum = (checksum * 31 + red * 65_536 + green * 256 + blue) % 1_000_000_007;
            if column % 9 == 4 {
                line.push(b" .:-=+*#%@"[((red + green + blue) * 10 / 766) as usize] as char);
            }
        }
        if row % 18 == 9 {
            println!("{}", line.trim_end());
        }
    }
    println!("{width} x {height} points, {} rays, checksum {checksum}", scene.rays);
}
