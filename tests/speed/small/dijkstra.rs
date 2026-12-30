fn push(heap: &mut Vec<(i64, i64)>, item: (i64, i64)) {
    heap.push(item);
    let mut at = heap.len() - 1;
    while at > 0 {
        let up = (at - 1) / 2;
        if heap[up] <= item {
            break;
        }
        heap[at] = heap[up];
        at = up;
    }
    heap[at] = item;
}

fn pop(heap: &mut Vec<(i64, i64)>) -> (i64, i64) {
    let (first, item) = (heap[0], heap.pop().unwrap());
    let (size, mut at) = (heap.len(), 0);
    if size == 0 {
        return first;
    }
    loop {
        let mut down = 2 * at + 1;
        if down >= size {
            break;
        }
        if down + 1 < size && heap[down + 1] < heap[down] {
            down += 1;
        }
        if item <= heap[down] {
            break;
        }
        heap[at] = heap[down];
        at = down;
    }
    heap[at] = item;
    first
}

fn main() {
    let size = 50_000i64;
    let way = |i: i64, k: i64| ((i * 7 + k * 13) % size, (i * k) % 17 + 1);
    let ways: Vec<Vec<(i64, i64)>> = (0..size).map(|i| (1..6).map(|k| way(i, k)).collect()).collect();
    let mut total = 0;
    for start in 0..5 {
        let mut far = vec![-1i64; size as usize];
        let mut heap = vec![(0, start)];
        while !heap.is_empty() {
            let (distance, place) = pop(&mut heap);
            if far[place as usize] >= 0 {
                continue;
            }
            far[place as usize] = distance;
            for &(to, cost) in &ways[place as usize] {
                if far[to as usize] < 0 {
                    push(&mut heap, (distance + cost, to));
                }
            }
        }
        total += far.iter().sum::<i64>();
    }
    println!("{total}");
}
