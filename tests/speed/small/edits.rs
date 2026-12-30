fn distance(a: &str, b: &str) -> i64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut table = vec![vec![0i64; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        table[i][0] = i as i64;
    }
    for j in 0..=b.len() {
        table[0][j] = j as i64;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            table[i][j] = (table[i - 1][j] + 1).min(table[i][j - 1] + 1).min(table[i - 1][j - 1] + cost);
        }
    }
    table[a.len()][b.len()]
}

fn main() {
    let first = "the quick brown fox jumps over the lazy dog ".repeat(20);
    let second = "a slow green turtle crawls under the busy cat ".repeat(20);
    println!("{}", (0..12).map(|i| distance(&first[i..], &second)).sum::<i64>());
}
