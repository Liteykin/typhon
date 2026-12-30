use std::f64::consts::PI;

trait Shape {
    fn area(&self) -> f64;
    fn grow(&mut self, by: f64);
}

struct Circle {
    #[allow(dead_code)]
    name: String,
    radius: f64,
}

struct Rect {
    #[allow(dead_code)]
    name: String,
    width: f64,
    height: f64,
}

struct Triangle(Rect);

impl Shape for Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }
    fn grow(&mut self, by: f64) {
        self.radius += by;
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.width * self.height
    }
    fn grow(&mut self, by: f64) {
        self.width += by;
    }
}

impl Shape for Triangle {
    fn area(&self) -> f64 {
        self.0.area() / 2.0
    }
    fn grow(&mut self, by: f64) {
        self.0.grow(by);
    }
}

fn main() {
    let mut shapes: Vec<Box<dyn Shape>> = vec![];
    for i in 0..3000 {
        let size = (i % 17 + 1) as f64;
        shapes.push(match i % 3 {
            0 => Box::new(Circle { name: "circle".to_string(), radius: size }),
            1 => Box::new(Rect { name: "box".to_string(), width: size, height: 2.0 }),
            _ => Box::new(Triangle(Rect { name: "box".to_string(), width: size, height: 3.0 })),
        });
    }
    let mut total = 0.0;
    for _ in 0..1000 {
        for shape in &mut shapes {
            total += shape.area();
            shape.grow(0.001);
        }
    }
    println!("{total}");
}
