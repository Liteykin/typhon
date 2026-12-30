// A `Point` of Python has an identity, and several lists can share it.
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn moved(&self, other: &Point) -> Box<Point> {
        Box::new(Point { x: self.x + other.x, y: self.y + other.y })
    }
}

fn main() {
    let mut points: Vec<Box<Point>> = (0..50_000).map(|i| Box::new(Point { x: i, y: i * 7 % 1000 })).collect();
    let by = Point { x: 3, y: -1 };
    for _ in 0..40 {
        points = points.iter().map(|point| point.moved(&by)).collect();
        for point in &mut points {
            if point.y < 0 {
                point.y += 1000;
            }
        }
    }
    let mut total = 0;
    for point in &points {
        total += point.x * 3 + point.y;
    }
    println!("{total}");
}
