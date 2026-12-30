use std::cell::RefCell;
use std::hint::black_box;
use std::rc::{Rc, Weak};

struct Node {
    number: i64,
    other: RefCell<Weak<Node>>,
}

fn node(number: i64) -> Rc<Node> {
    Rc::new(Node { number, other: RefCell::new(Weak::new()) })
}

fn main() {
    let mut total = 0;
    for number in 0..black_box(3_000_000) {
        let (a, b) = (node(number), node(number + 1));
        *a.other.borrow_mut() = Rc::downgrade(&b);
        *b.other.borrow_mut() = Rc::downgrade(&a);
        total += a.number;
        black_box((&a, &b));
    }
    println!("{total}");
}
