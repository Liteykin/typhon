#[derive(Clone, Copy)]
struct Vector {
    x: f64,
    y: f64,
}

impl Vector {
    fn add(self, other: Vector) -> Vector {
        Vector { x: self.x + other.x, y: self.y + other.y }
    }

    fn scale(self, k: f64) -> Vector {
        Vector { x: self.x * k, y: self.y * k }
    }
}

struct Particle {
    place: Vector,
    speed: Vector,
}

fn step(particles: &mut [Particle], dt: f64) {
    for p in particles {
        p.place = p.place.add(p.speed.scale(dt));
        if p.place.x > 100.0 {
            p.speed = p.speed.scale(-1.0);
        }
    }
}

fn run(count: i64, rounds: i64) -> f64 {
    let at = |i: i64| Particle {
        place: Vector { x: (i % 90) as f64, y: 0.0 },
        speed: Vector { x: (i % 7) as f64, y: 1.0 },
    };
    let mut particles: Vec<Particle> = (0..count).map(at).collect();
    for _ in 0..rounds {
        step(&mut particles, 0.01);
    }
    let mut total = 0.0;
    for p in &particles {
        total += p.place.x + p.place.y;
    }
    total
}

fn main() {
    println!("{:?}", run(1_000, 3_000));
}
