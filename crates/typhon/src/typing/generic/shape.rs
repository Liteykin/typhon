//! Types as they are written, and what several of them have in common.

/// A type, or what is known about it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Shape {
    /// An unknown type.
    Hole,
    /// A type parameter, by its number.
    Var(usize),
    /// The class that contains the type.
    Own(String),
    Maybe(Box<Shape>),
    Name(String, Vec<Shape>),
    /// The parameters of a `Callable`.
    List(Vec<Shape>),
}

use Shape::*;

impl Shape {
    pub fn new(text: &str) -> Shape {
        let text = text.trim();
        if let Some(inner) = text.strip_suffix(" | None") {
            return Maybe(Box::new(Shape::new(inner)));
        }
        match text.strip_suffix(']').and_then(|text| text.split_once('[')) {
            Some(("", parts)) => List(split(parts)),
            Some((name, parts)) if !parts.is_empty() => Name(name.to_string(), split(parts)),
            _ => Name(text.to_string(), vec![]),
        }
    }

    fn parts(&self) -> &[Shape] {
        match self {
            Maybe(inner) => std::slice::from_ref(inner),
            Name(_, parts) | List(parts) => parts,
            _ => &[],
        }
    }

    /// The same shape with other parts.
    fn with(&self, mut parts: Vec<Shape>) -> Shape {
        match self {
            Maybe(_) => parts.pop().map_or(Hole, |inner| match inner {
                Hole | Maybe(_) => inner,
                _ => Maybe(Box::new(inner)),
            }),
            Name(name, _) => Name(name.clone(), parts),
            List(_) => List(parts),
            _ => self.clone(),
        }
    }

    /// Replaces each name without type arguments.
    pub fn map(self, change: &mut impl FnMut(&str) -> Shape) -> Shape {
        match &self {
            Name(name, parts) if parts.is_empty() => change(name),
            _ => self.with(self.parts().iter().map(|part| part.clone().map(change)).collect()),
        }
    }

    pub fn renumber(self, number: &impl Fn(usize) -> usize) -> Shape {
        match &self {
            Var(var) => Var(number(*var)),
            _ => self.with(self.parts().iter().map(|part| part.clone().renumber(number)).collect()),
        }
    }

    pub fn holes(&self) -> usize {
        (*self == Hole) as usize + self.parts().iter().map(Shape::holes).sum::<usize>()
    }

    pub fn vars(&self, each: &mut impl FnMut(usize)) {
        if let Var(var) = self {
            each(*var);
        }
        self.parts().iter().for_each(|part| part.vars(each));
    }

    /// Whether a type parameter is an argument of one of these classes, as in `Stack[T]`.
    pub fn is_in(&self, var: usize, is_class: &impl Fn(&str) -> bool) -> bool {
        let is_it = matches!(self, Name(name, parts) if is_class(name) && parts.contains(&Var(var)));
        is_it || self.parts().iter().any(|part| part.is_in(var, is_class))
    }

    pub fn names(&self, each: &mut impl FnMut(&str)) {
        if let Name(name, _) | Own(name) = self {
            each(name);
        }
        self.parts().iter().for_each(|part| part.names(each));
    }

    pub fn has(&self, name: &str) -> bool {
        let mut is_there = false;
        self.names(&mut |other| is_there |= other == name);
        is_there
    }

    /// Writes the type. `own` are the type parameters of the class around it.
    pub fn text(&self, names: &[String], own: &[usize]) -> String {
        let all = |parts: &[Shape]| parts.iter().map(|part| part.text(names, own)).collect::<Vec<_>>().join(", ");
        match self {
            Hole => "?".into(),
            Var(var) => names.get(*var).cloned().unwrap_or("?".into()),
            Own(name) if own.is_empty() => name.clone(),
            Own(name) => Name(name.clone(), own.iter().map(|&var| Var(var)).collect()).text(names, own),
            Maybe(inner) => format!("{} | None", inner.text(names, own)),
            Name(name, parts) if parts.is_empty() => name.clone(),
            Name(name, parts) => format!("{name}[{}]", all(parts)),
            List(parts) => format!("[{}]", all(parts)),
        }
    }

    /// Combines both, if they don't contradict each other.
    fn meet(&self, other: &Shape) -> Option<Shape> {
        match (self, other) {
            (Hole, one) | (one, Hole) => Some(one.clone()),
            _ if self == other => Some(self.clone()),
            _ if self.is_like(other) => {
                let parts = self.parts().iter().zip(other.parts()).map(|(a, b)| a.meet(b));
                Some(self.with(parts.collect::<Option<_>>()?))
            }
            _ => None,
        }
    }

    /// Whether only the parts can be different.
    fn is_like(&self, other: &Shape) -> bool {
        let is_same = match (self, other) {
            (Maybe(_), Maybe(_)) | (List(_), List(_)) => true,
            (Name(a, _), Name(b, _)) => a == b,
            _ => false,
        };
        is_same && self.parts().len() == other.parts().len() && !self.parts().is_empty()
    }

    /// Calls `each` with the pairs of names that are at the same place in both.
    pub fn pairs(&self, other: &Shape, each: &mut impl FnMut(&str, &str)) {
        match (self, other) {
            (Maybe(a), Maybe(b)) => a.pairs(b, each),
            (Maybe(a), b) | (b, Maybe(a)) => a.pairs(b, each),
            (Name(a, x), Name(b, y)) if x.is_empty() && y.is_empty() => each(a, b),
            _ if self.is_like(other) => self.parts().iter().zip(other.parts()).for_each(|(a, b)| a.pairs(b, each)),
            _ => {}
        }
    }
}

/// Splits `int, dict[str, int]` at the commas outside of brackets.
fn split(text: &str) -> Vec<Shape> {
    let (mut parts, mut depth, mut start) = (vec![], 0, 0);
    for (at, c) in text.char_indices() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(Shape::new(&text[start..at]));
                start = at + 1;
            }
            _ => {}
        }
    }
    if !text[start..].trim().is_empty() {
        parts.push(Shape::new(&text[start..]));
    }
    parts
}

/// Finds a common type for a parameter that gets lists and tuples, from the types of their items.
/// `in_loops` has the types that objects of the program's own classes give in a loop.
pub fn widen(row: &mut [Shape], in_loops: &[Option<Shape>]) {
    const VIEWS: [&str; 3] = ["Sequence", "Collection", "Iterable"];
    let item = |shape: &Shape, in_loop: &Option<Shape>| {
        if let Some(item) = in_loop {
            return Some((2, item.clone()));
        }
        let Name(name, parts) = shape else { return None };
        let view = match &name[..] {
            "str" => return Some((0, shape.clone())),
            "dict" => return Some((1, parts.first()?.clone())),
            "list" | "tuple" | "Sequence" => 0,
            "set" | "Collection" => 1,
            "Iterable" | "Iterator" => 2,
            _ => return None,
        };
        let is_rest = |part: &Shape| matches!(part, Name(name, _) if name == "...");
        let first = parts.first()?;
        parts.iter().all(|part| part == first || is_rest(part)).then(|| (view, first.clone()))
    };
    let known: Vec<(&Shape, &Option<Shape>)> = row.iter().zip(in_loops).filter(|(shape, _)| **shape != Hole).collect();
    let is_same = known.windows(2).all(|two| two[0].0 == two[1].0 || two[0].0.is_like(two[1].0));
    // Several classes can have more in common than that.
    let has_other = known.iter().any(|(_, in_loop)| in_loop.is_none());
    let items: Option<Vec<(usize, Shape)>> = known.into_iter().map(|(shape, in_loop)| item(shape, in_loop)).collect();
    let Some(items) = items.filter(|items| !is_same && has_other && !items.is_empty()) else { return };
    let view = items.iter().map(|item| item.0).max().unwrap_or(0);
    for (shape, (_, item)) in row.iter_mut().filter(|shape| **shape != Hole).zip(items) {
        *shape = Name(VIEWS[view].to_string(), vec![item]);
    }
}

/// The type parameters of one function or class: the type that each of them stands for in each
/// copy.
#[derive(Default)]
pub struct Vars {
    pub all: Vec<Vec<Shape>>,
}

impl Vars {
    /// The type that fits a place in all copies, from the type that it has in each. The same
    /// differences always become the same type parameter.
    pub fn common(&mut self, row: &[Shape]) -> Shape {
        let known: Vec<&Shape> = row.iter().filter(|shape| **shape != Hole).collect();
        let Some(first) = known.first() else { return Hole };
        let is_none = |shape: &Shape| matches!(shape, Name(name, _) if name == "None");
        if known.iter().any(|shape| matches!(shape, Maybe(_))) || known.iter().any(|shape| is_none(shape)) {
            if known.iter().all(|shape| is_none(shape)) {
                return if known.len() == row.len() { (*first).clone() } else { Hole };
            }
            let inner = row.iter().map(|shape| match shape {
                Maybe(inner) => (**inner).clone(),
                shape if is_none(shape) => Hole,
                _ => shape.clone(),
            });
            return Maybe(Box::new(Hole)).with(vec![self.common(&inner.collect::<Vec<_>>())]);
        }
        if known.iter().all(|shape| shape.is_like(first)) {
            let parts = (0..first.parts().len()).map(|part| {
                let parts = row.iter().map(|shape| shape.parts().get(part).cloned().unwrap_or(Hole));
                self.common(&parts.collect::<Vec<_>>())
            });
            return first.with(parts.collect());
        }
        let is_constant = known.iter().all(|shape| shape == first);
        if is_constant && known.len() == row.len() {
            return (*first).clone();
        }
        let same = self.all.iter_mut().enumerate().find_map(|(at, var)| {
            let both = var.iter().zip(row).filter(|(a, b)| **a != Hole && **b != Hole).count();
            let all: Vec<Shape> = var.iter().zip(row).map(|(a, b)| a.meet(b)).collect::<Option<_>>()?;
            (both > 0).then(|| {
                *var = all;
                at
            })
        });
        match same {
            Some(at) => Var(at),
            None if is_constant => (*first).clone(),
            None => {
                self.all.push(row.to_vec());
                Var(self.all.len() - 1)
            }
        }
    }
}
