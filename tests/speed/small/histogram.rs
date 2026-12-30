use std::collections::HashMap;

fn main() {
    let mut counts: HashMap<i64, i64> = HashMap::new();
    let mut x: i64 = 1;
    for _ in 0..3_000_000 {
        x = x * 1103515245 % 2147483647;
        *counts.entry(x % 10007).or_insert(0) += 1;
    }
    println!("{} {}", counts.len(), counts.values().max().unwrap());
}
