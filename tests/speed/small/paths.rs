use std::collections::{HashMap, HashSet};

/// How far apart two corners of a field with walls are.
fn steps(size: i64) -> i64 {
    let all = (0..size).flat_map(|x| (0..size).map(move |y| (x, y)));
    let walls: HashSet<(i64, i64)> = all.filter(|&(x, y)| (x * 7 + y * 13) % 5 == 0 && x != y).collect();
    let mut far: HashMap<(i64, i64), i64> = HashMap::from([((0, 0), 0)]);
    let mut queue = vec![(0, 0)];
    let mut next = 0;
    while next < queue.len() {
        let (x, y) = queue[next];
        next += 1;
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            let place = (x + dx, y + dy);
            let inside = 0 <= place.0 && place.0 < size && 0 <= place.1 && place.1 < size;
            if inside && !walls.contains(&place) && !far.contains_key(&place) {
                far.insert(place, far[&(x, y)] + 1);
                queue.push(place);
            }
        }
    }
    far.get(&(size - 1, size - 1)).copied().unwrap_or(-1) + far.len() as i64
}

fn main() {
    println!("{}", steps(400));
}
