use std::collections::VecDeque;

fn flood(size: i64) -> i64 {
    let walls: Vec<bool> = (0..size).flat_map(|y| (0..size).map(move |x| (x * 7 + y * 13) % 11 == 3)).collect();
    let mut far = vec![-1i64; (size * size) as usize];
    far[0] = 0;
    let mut line = VecDeque::from([0i64]);
    let mut last = 0;
    while let Some(place) = line.pop_front() {
        last = far[place as usize];
        let (x, y) = (place % size, place / size);
        for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
            if 0 <= x + dx && x + dx < size && 0 <= y + dy && y + dy < size {
                let to = ((y + dy) * size + x + dx) as usize;
                if far[to] < 0 && !walls[to] {
                    far[to] = last + 1;
                    line.push_back(to as i64);
                }
            }
        }
    }
    last + far.iter().sum::<i64>()
}

fn main() {
    println!("{}", flood(1500));
}
