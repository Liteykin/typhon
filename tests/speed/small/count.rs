use std::collections::HashMap;

fn main() {
    let words: Vec<String> = (0..20000i64).map(|i| format!("w{}", i * 7919 % 5003)).collect();
    let mut counts: HashMap<&str, i64> = HashMap::new();
    for _ in 0..60 {
        for word in &words {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    println!("{} {} {}", counts.len(), counts["w1"], counts.values().sum::<i64>());
}
