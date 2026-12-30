struct Tree {
    left: Option<Box<Tree>>,
    right: Option<Box<Tree>>,
}

fn make(depth: i64) -> Box<Tree> {
    if depth == 0 {
        return Box::new(Tree { left: None, right: None });
    }
    Box::new(Tree { left: Some(make(depth - 1)), right: Some(make(depth - 1)) })
}

fn count(tree: &Tree) -> i64 {
    let mut result = 1;
    if let Some(left) = &tree.left {
        result += count(left);
    }
    if let Some(right) = &tree.right {
        result += count(right);
    }
    result
}

fn run(depth: i64, rounds: i64) -> i64 {
    let mut total = 0;
    for _ in 0..rounds {
        total += count(&make(depth));
    }
    total
}

fn main() {
    println!("{}", run(16, 20));
}
