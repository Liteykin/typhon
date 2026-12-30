use std::collections::HashSet;

fn main() {
    let a: HashSet<i64> = (0..50_000).map(|i| i * 3).collect();
    let b: HashSet<i64> = (0..50_000).map(|i| i * 5).collect();
    let mut total = 0;
    for _ in 0..10 {
        total += (&a & &b).len() + (&a | &b).len() + (&a - &b).len();
        for i in 0..100_000 {
            if a.contains(&i) && !b.contains(&i) {
                total += 1;
            }
        }
    }
    println!("{total}");
}
