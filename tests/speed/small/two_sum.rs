use std::collections::HashMap;

fn pairs(numbers: &[i64], target: i64) -> i64 {
    let mut seen: HashMap<i64, i64> = HashMap::new();
    let mut found = 0;
    for (i, &n) in numbers.iter().enumerate() {
        if let Some(other) = seen.get(&(target - n)) {
            found += i as i64 - other;
        }
        seen.insert(n, i as i64);
    }
    found
}

fn main() {
    let numbers: Vec<i64> = (0..200_000).map(|i| i * 7919 % 1000003).collect();
    let mut total = 0;
    for target in 900_000..900_010 {
        total += pairs(&numbers, target);
    }
    println!("{total}");
}
