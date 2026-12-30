fn escape(x: f64, y: f64, limit: i64) -> i64 {
    let (mut a, mut b) = (0.0, 0.0);
    for i in 0..limit {
        if a * a + b * b > 4.0 {
            return i;
        }
        (a, b) = (a * a - b * b + x, 2.0 * a * b + y);
    }
    limit
}

fn total(size: i64, limit: i64) -> i64 {
    let mut result = 0;
    for row in 0..size {
        for column in 0..size {
            let (x, y) = (column as f64 / size as f64 * 3.0 - 2.0, row as f64 / size as f64 * 2.0 - 1.0);
            result += escape(x, y, limit);
        }
    }
    result
}

fn main() {
    println!("{}", total(300, 200));
}
