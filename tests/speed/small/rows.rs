use std::collections::HashMap;

fn table(count: i64) -> String {
    let rows: Vec<String> =
        (0..count).map(|i| format!("{i},name{},{},city{}", i % 100, i * 37 % 1000, i % 7)).collect();
    rows.join("\n")
}

fn summary(text: &str) -> (HashMap<String, i64>, String) {
    let mut totals: HashMap<String, i64> = HashMap::new();
    let mut out: Vec<String> = vec![];
    for line in text.lines() {
        let parts: Vec<&str> = line.split(',').collect();
        let [number, name, amount, city] = parts[..] else { panic!("this is no row") };
        *totals.entry(city.to_string()).or_insert(0) += amount.parse::<i64>().unwrap();
        if number.parse::<i64>().unwrap() % 2 == 0 {
            out.push(name.to_uppercase() + ";" + city + ";" + amount);
        }
    }
    (totals, out.join("\n"))
}

fn main() {
    let text = table(100_000);
    let mut size = 0;
    for _ in 0..5 {
        let (totals, again) = summary(&text);
        size += again.chars().count() as i64 + totals["city3"];
    }
    println!("{size}");
}
