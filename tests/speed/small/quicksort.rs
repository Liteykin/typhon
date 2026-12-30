fn numbers(count: usize) -> Vec<i64> {
    let mut state: i64 = 42;
    let mut out = vec![];
    for _ in 0..count {
        state = (state * 1_103_515_245 + 12_345) % 2_147_483_648;
        out.push(state);
    }
    out
}

fn quicksort(xs: &mut [i64], low: i64, high: i64) {
    if low >= high {
        return;
    }
    let pivot = xs[((low + high) / 2) as usize];
    let (mut i, mut j) = (low, high);
    while i <= j {
        while xs[i as usize] < pivot {
            i += 1;
        }
        while xs[j as usize] > pivot {
            j -= 1;
        }
        if i <= j {
            xs.swap(i as usize, j as usize);
            i += 1;
            j -= 1;
        }
    }
    quicksort(xs, low, j);
    quicksort(xs, i, high);
}

fn main() {
    let mut xs = numbers(1_000_000);
    let high = xs.len() as i64 - 1;
    quicksort(&mut xs, 0, high);
    println!("{} {} {}", xs[0], xs[500_000], xs[xs.len() - 1]);
}
