use std::collections::HashMap;

fn number(text: &str) -> i64 {
    text.parse().unwrap_or(-1)
}

fn count(known: &HashMap<String, i64>, words: &[String]) -> i64 {
    let mut total = 0;
    for word in words {
        total += known.get(word).copied().unwrap_or(1);
    }
    total
}

fn at(items: &[i64], index: usize) -> i64 {
    items.get(index).copied().unwrap_or(0)
}

fn main() {
    let words: Vec<String> = ["one", "12", "three", "4", "five", "-6", "7x", "88"].map(String::from).to_vec();
    let known: HashMap<String, i64> = [("one", 10), ("three", 30), ("five", 50)].map(|(k, v)| (k.to_string(), v)).into();
    let items: Vec<i64> = (0..100).collect();
    let mut total = 0;
    for i in 0..200_000 {
        for word in &words {
            total += number(word);
        }
        total += count(&known, &words);
        total += at(&items, i % 150);
    }
    println!("{total}");
}
