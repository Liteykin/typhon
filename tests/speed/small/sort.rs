fn numbers(count: usize) -> Vec<i64> {
    let mut state: i64 = 42;
    let mut out = vec![];
    for _ in 0..count {
        state = (state * 1_103_515_245 + 12_345) % 2_147_483_648;
        out.push(state);
    }
    out
}

fn run(count: usize, rounds: usize) -> i64 {
    let xs = numbers(count);
    let mut total = 0;
    for i in 0..rounds {
        let mut ys = xs.clone();
        ys.sort();
        total += ys[i];
    }
    total
}

fn main() {
    println!("{}", run(200_000, 10));
}
