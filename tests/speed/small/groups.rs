use std::collections::HashMap;

fn main() {
    let mut total = 0;
    for size in 1..21 {
        let mut groups: HashMap<i64, Vec<i64>> = HashMap::new();
        for i in 0..50_000 {
            groups.entry(i * 31 % (size * 100)).or_default().push(i);
        }
        for (key, group) in &groups {
            total += key * group.len() as i64 + group[group.len() - 1];
        }
    }
    println!("{total}");
}
