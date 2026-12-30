use std::collections::VecDeque;

fn run(rounds: i64, size: i64) -> i64 {
    let mut line: VecDeque<i64> = (0..size).collect();
    let mut total = 0;
    for i in 0..rounds {
        line.push_back(i & 1023);
        total += line.pop_front().unwrap();
        if i % 64 == 0 {
            line.push_back(total & 255);
        } else if i % 64 == 32 {
            total += line.pop_back().unwrap();
        }
    }
    total + line.len() as i64
}

fn main() {
    println!("{}", run(20_000_000, 100));
}
