fn adder(n: i64) -> Box<dyn Fn(i64) -> i64> {
    Box::new(move |x| x + n)
}

fn scaler(n: i64) -> Box<dyn Fn(i64) -> i64> {
    Box::new(move |x| (x * n).rem_euclid(1_000_003))
}

fn main() {
    let mut steps: Vec<Box<dyn Fn(i64) -> i64>> = vec![];
    for i in 0..8 {
        steps.push(if i % 3 == 0 { scaler(i + 2) } else { adder(i) });
    }
    let mut total = 0;
    for i in 0..2_000_000 {
        let mut x = i;
        for step in &steps {
            x = step(x);
        }
        total += x;
    }
    println!("{total}");
}
