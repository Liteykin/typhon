//! Values that classes of the library stand for, such as a kept `range` or `3j`.
//!
//! The text of a program says whether it has some. Seeing one too many only costs a little time,
//! but the checker needs all of them.

use super::{Parser, Result, fields};
use crate::token::Kind;
use crate::tree::{BinaryOp, Expr, ExprId, List, Name};
use typhon_base::Source;

/// The functions and methods that go over a `range` right away.
#[rustfmt::skip]
const TAKERS: [&str; 17] = [
    "all", "any", "enumerate", "extend", "filter", "join", "list", "map", "max", "min", "reversed", "set", "sorted",
    "sum", "tuple", "update", "zip",
];

fn is_part(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The name at the end of a text, or nothing.
fn last_name(text: &str) -> &str {
    &text[text.trim_end_matches(is_part).len()..]
}

/// Whether there is a `range` that isn't written right where something goes over it.
pub(super) fn keeps_range(text: &str) -> bool {
    text.match_indices("range").any(|(at, name)| {
        let (before, after) = (&text[..at], &text[at + name.len()..]);
        if before.ends_with(is_part) || before.ends_with('.') || after.starts_with(is_part) {
            return false;
        }
        let before = before.trim_end_matches(' ');
        let word = last_name(before);
        if !after.starts_with('(') {
            // In a sentence, it is between other words.
            return word.is_empty() || matches!(word, "is" | "not" | "else" | "return");
        }
        if after.starts_with("(*") {
            return true;
        }
        let after = after_call(after).trim_start_matches(' ');
        let is_used = after.starts_with(['[', '.', '=', '!']) || after.starts_with("or ");
        is_used || word != "in" && !before.ends_with('*') && !TAKERS.contains(&around(before))
    })
}

/// What comes after the arguments of a call.
fn after_call(text: &str) -> &str {
    let mut open = 0;
    let end = text.bytes().position(|b| {
        open += matches!(b, b'(' | b'[') as i32 - matches!(b, b')' | b']') as i32;
        open == 0
    });
    end.map_or("", |end| &text[end + 1..])
}

/// The name of what is called with an argument that comes after this.
fn around(text: &str) -> &str {
    let mut open = 1;
    let start = text.bytes().rposition(|b| {
        open -= matches!(b, b'(' | b'[' | b'{') as i32 - matches!(b, b')' | b']' | b'}') as i32;
        open == 0
    });
    start.map_or("", |start| last_name(&text[..start]))
}

/// Whether there is a number like `3j`.
pub(super) fn has_imaginary(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.windows(2).enumerate().any(|(at, pair)| {
        pair[1] | 32 == b'j'
            && matches!(pair[0], b'0'..=b'9' | b'.')
            && !bytes.get(at + 2).is_some_and(|&next| next.is_ascii_alphanumeric() || next == b'_')
    })
}

/// Whether a program can need the file with all of these.
pub(super) fn has_some(text: &str) -> bool {
    text.contains("slice")
        || text.contains("Ellipsis")
        || has_views(text)
        || has_complex(text)
        || keeps_range(text)
        || asks_by_name(text)
        || has_any_class(text)
        || has_descriptors(text)
        || text.contains("SimpleNamespace")
}

/// Whether an annotation of a program can be `type`, for any class.
pub(super) fn has_any_class(text: &str) -> bool {
    text.contains("type[Any]")
        || text.contains("type[object]")
        || text.match_indices("type").any(|(at, word)| {
            let is_in_name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.');
            !text[..at].ends_with(is_in_name)
                && matches!(
                    text[at + word.len()..].trim_start_matches(' ').chars().next(),
                    None | Some(',' | ')' | ']' | ':' | '=' | '|' | '"' | '\'' | '#' | '\n' | '\r')
                )
        })
}

/// Whether a class of a program can say what its objects do as attributes of another class.
pub(super) fn has_descriptors(text: &str) -> bool {
    ["__get__", "__set__", "__delete__"].iter().any(|name| text.contains(name))
}

/// Whether a program can have a `memoryview`.
pub(super) fn has_views(text: &str) -> bool {
    ["memoryview", "getbuffer", "Buffer", "__buffer__"].iter().any(|word| text.contains(word))
}

/// Whether a program can have an `Any`, which is what the attributes of a `SimpleNamespace` are.
pub(super) fn has_any(text: &str) -> bool {
    text.contains("Any") || text.contains("SimpleNamespace")
}

/// Whether a program can ask for attributes by their names.
pub(super) fn asks_by_name(text: &str) -> bool {
    ["getattr", "setattr", "hasattr", "delattr"].iter().any(|name| text.contains(name)) || fields::asks_for_fields(text)
}

/// Whether classes or objects of a program can say themselves what `object.name` is.
pub(super) fn has_hooks(text: &str) -> bool {
    has_descriptors(text)
        || ["__getattr__", "__getattribute__", "setattr", "__dict__", "SimpleNamespace"]
            .iter()
            .any(|name| text.contains(name))
}

/// Whether a program can have complex numbers.
pub(super) fn has_complex(text: &str) -> bool {
    ["complex", "cmath", "SupportsComplex"].iter().any(|name| text.contains(name)) || has_imaginary(text)
}

impl Parser<'_> {
    /// `3j`, which is `complex(0.0, 3.0)`.
    #[cold]
    pub(super) fn imaginary(&mut self, value: f64, lo: u32) -> Result<ExprId> {
        self.library_file(Source::VALUES)?;
        let (zero, value) = (self.add(Expr::Float(0.0), lo), self.add(Expr::Float(value), lo));
        let callee = self.of_library(Source::VALUES, "complex");
        Ok(self.call_with(callee, &[zero, value], lo))
    }

    /// `...` where a value is needed, which has the name `Ellipsis`, too.
    pub(super) fn ellipsis(&mut self, lo: u32) -> Result<ExprId> {
        self.need_value("ellipsis")?;
        let name = self.of_library(Source::VALUES, "_Ellipsis");
        if self.sentinel_type(name) == name {
            let class = self.of_library(Source::VALUES, "_ellipsis");
            self.tree.sentinels.push((name, class));
        }
        Ok(self.add(Expr::Name(name), lo))
    }

    /// Starts again with this class if it isn't there, even if other parts of its file are.
    fn need_value(&mut self, class: &str) -> Result<()> {
        let is_it = |name: Name| self.tree.name(name) == class && self.source.file_of(name.at) == Source::VALUES;
        if self.tree.classes.iter().any(|class| is_it(class.name)) { Ok(()) } else { self.need(Source::VALUES) }
    }

    /// `grid[1, 2:3]`, where a tuple was read up to the first colon. What an object gets is a tuple
    /// with `slice(2, 3)` in it.
    pub(super) fn several_slices(&mut self, before: List, lo: u32) -> Result<ExprId> {
        let mut items = self.tree.items[before.range()].to_vec();
        self.tree.items.truncate(before.start as usize);
        self.tree.exprs.pop();
        self.tree.expr_spans.pop();
        let ends_with_comma = self.source.padded().as_bytes()[self.last as usize - 1] == b',';
        let first = if ends_with_comma { None } else { items.pop() };
        let from = first.map_or(self.tok.lo, |first| self.tree.span(first).lo);
        let bounds = self.bounds(first)?;
        items.push(self.slice_object(bounds, from)?);
        self.slices_after(items, lo)
    }

    /// The rest of such an index, after its first slice.
    pub(super) fn slices_after(&mut self, mut items: Vec<ExprId>, lo: u32) -> Result<ExprId> {
        while self.eat(Kind::Comma) && !self.is(Kind::CloseBracket) {
            let from = self.tok.lo;
            let first = if self.is(Kind::Colon) { None } else { Some(self.spread_or(Kind::Star, true)?) };
            items.push(match first {
                Some(item) if !self.is(Kind::Colon) => item,
                _ => {
                    let bounds = self.bounds(first)?;
                    self.slice_object(bounds, from)?
                }
            });
        }
        let start = self.tree.items.len() as u32;
        self.tree.items.extend(&items);
        Ok(self.add(Expr::Tuple(List { start, len: items.len() as u32 }), lo))
    }

    pub(super) fn slice_object(&mut self, bounds: [Option<ExprId>; 3], lo: u32) -> Result<ExprId> {
        self.need_value("slice")?;
        let callee = self.of_library(Source::VALUES, "slice");
        let bounds = bounds.map(|bound| bound.unwrap_or_else(|| self.add(Expr::NoneValue, lo)));
        Ok(self.call_with(callee, &bounds, lo))
    }

    /// The number of a pattern, which can have two parts as in `case 1 - 2j`.
    pub(super) fn number_in_pattern(&mut self) -> Result<ExprId> {
        let lo = self.tok.lo;
        let real = self.unary()?;
        let op = match self.tok.kind {
            Kind::Plus => BinaryOp::Add,
            Kind::Minus => BinaryOp::Sub,
            _ => return Ok(real),
        };
        self.advance();
        let imag = self.unary()?;
        Ok(self.add(Expr::Binary(op, real, imag), lo))
    }
}
