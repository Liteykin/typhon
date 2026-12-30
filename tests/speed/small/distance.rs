fn distance(a: &str, b: &str) -> i64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<i64> = (0..=b.len() as i64).collect();
    for i in 0..a.len() {
        let mut before = row[0];
        row[0] = i as i64 + 1;
        for j in 0..b.len() {
            let cost = if a[i] == b[j] { before } else { before + 1 };
            before = row[j + 1];
            row[j + 1] = cost.min(row[j] + 1).min(before + 1);
        }
    }
    row[b.len()]
}

fn main() {
    let first = "kitten sitting on a mat".repeat(100);
    let second = "sitting kitten at the mall".repeat(100);
    println!("{}", distance(&first, &second));
}
