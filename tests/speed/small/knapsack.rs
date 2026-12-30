fn best(weights: &[usize], values: &[i64], room: usize) -> i64 {
    assert!(weights.len() == values.len());
    let mut table = vec![0; room + 1];
    for i in 0..weights.len() {
        let (weight, value) = (weights[i], values[i]);
        for left in (weight..=room).rev() {
            table[left] = table[left].max(table[left - weight] + value);
        }
    }
    table[room]
}

fn main() {
    let weights: Vec<usize> = (0..400).map(|i| i * 37 % 91 + 5).collect();
    let values: Vec<i64> = (0..400).map(|i| i * 53 % 97 + 1).collect();
    println!("{}", best(&weights, &values, 100_000));
}
