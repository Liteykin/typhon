use std::collections::HashSet;

fn numbers(xs: &[i64]) -> usize {
    let (mut seen, mut twice) = (HashSet::new(), HashSet::new());
    for &x in xs {
        if seen.contains(&x) {
            twice.insert(x);
        }
        seen.insert(x);
    }
    seen.len() * 3 + twice.len()
}

fn texts(xs: &[String]) -> usize {
    let (mut seen, mut twice): (HashSet<&str>, HashSet<&str>) = (HashSet::new(), HashSet::new());
    for x in xs {
        if seen.contains(&**x) {
            twice.insert(x);
        }
        seen.insert(x);
    }
    seen.len() * 3 + twice.len()
}

fn main() {
    let xs: Vec<i64> = (0..60_000).map(|i| i * 7919 % 30_011).collect();
    let names: Vec<String> = xs.iter().map(|x| format!("key-{x}")).collect();
    let mut total = 0;
    for _ in 0..20 {
        total += numbers(&xs) + texts(&names);
    }
    println!("{total}");
}
