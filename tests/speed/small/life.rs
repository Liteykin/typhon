use std::collections::{HashMap, HashSet};

fn step(cells: &HashSet<(i64, i64)>) -> HashSet<(i64, i64)> {
    let mut near: HashMap<(i64, i64), i64> = HashMap::new();
    for &(x, y) in cells {
        for dx in -1..2 {
            for dy in -1..2 {
                if dx != 0 || dy != 0 {
                    *near.entry((x + dx, y + dy)).or_insert(0) += 1;
                }
            }
        }
    }
    let lives = |place: &(i64, i64), count: i64| count == 3 || count == 2 && cells.contains(place);
    near.iter().filter(|&(place, &count)| lives(place, count)).map(|(place, _)| *place).collect()
}

fn main() {
    let field = (0..100).flat_map(|x| (0..100).map(move |y| (x, y)));
    let mut cells: HashSet<(i64, i64)> = field.filter(|(x, y)| (x * x + y * 3) % 7 < 3).collect();
    for _ in 0..30 {
        cells = step(&cells);
    }
    let (x, y) = cells.iter().fold((0, 0), |sum, cell| (sum.0 + cell.0, sum.1 + cell.1));
    println!("{} {x} {y}", cells.len());
}
