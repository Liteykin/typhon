//! Special methods of built-in types that a program calls by their names: `xs.__len__()` does what
//! `len(xs)` does, and becomes that.

use crate::asked::Reply;
use crate::walk::Checker;
use crate::{Kind, Ty};
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Arg, BinaryOp, Builtin, CompareOp, Expr, ExprId, Side, Sym, UnaryOp, listed};

/// What such a method does with its object and what it gets.
enum Does {
    Unary(UnaryOp),
    Binary(BinaryOp),
    Compare(CompareOp),
    Item,
    BuiltIn(Builtin),
    /// A function of the library with several versions.
    Library(&'static str),
}

/// What a method with this name does, and how many values it needs.
fn does(name: Sym) -> Option<(Does, std::ops::RangeInclusive<usize>)> {
    let built_in = |builtin| Some((Does::BuiltIn(builtin), 0..=0));
    let library = |name, count| Some((Does::Library(name), count..=count));
    match name {
        Sym::LEN => built_in(Builtin::Len),
        Sym::BOOL => built_in(Builtin::Bool),
        Sym::INT => built_in(Builtin::Int),
        Sym::FLOAT => built_in(Builtin::Float),
        Sym::STR => built_in(Builtin::Str),
        Sym::REPR => built_in(Builtin::Repr),
        Sym::HASH => built_in(Builtin::Hash),
        Sym::ABS => built_in(Builtin::Abs),
        Sym::ITER => built_in(Builtin::Iter),
        Sym::NEXT => built_in(Builtin::Next),
        Sym::REVERSED => built_in(Builtin::Reversed),
        Sym::ROUND => Some((Does::BuiltIn(Builtin::Round), 0..=1)),
        Sym::FORMAT => Some((Does::BuiltIn(Builtin::Format), 1..=1)),
        Sym::NEG => Some((Does::Unary(UnaryOp::Neg), 0..=0)),
        Sym::POS => Some((Does::Unary(UnaryOp::Pos), 0..=0)),
        Sym::INVERT => Some((Does::Unary(UnaryOp::Invert), 0..=0)),
        Sym::GET_ITEM => Some((Does::Item, 1..=1)),
        Sym::SET_ITEM => library("_set_item", 2),
        Sym::DELETE_ITEM => library("_delete_item", 1),
        Sym::CONTAINS => library("_contains", 1),
        Sym::INDEX => library("_index", 0),
        Sym::FLOOR => library("_floor", 0),
        Sym::CEIL => library("_ceil", 0),
        Sym::TRUNC => library("_trunc", 0),
        Sym::COMPLEX => library("_complex", 0),
        Sym::RIGHT_ADD => library("_add_to", 1),
        Sym::RIGHT_MUL => library("_multiply", 1),
        Sym::RIGHT_SUB => library("_right_sub", 1),
        Sym::RIGHT_DIV => library("_right_truediv", 1),
        Sym::RIGHT_FLOOR_DIV => library("_right_floordiv", 1),
        Sym::RIGHT_MOD => library("_right_mod", 1),
        Sym::RIGHT_POW => library("_right_pow", 1),
        Sym::RIGHT_AND => library("_right_and", 1),
        Sym::RIGHT_OR => library("_right_or", 1),
        Sym::RIGHT_XOR => library("_right_xor", 1),
        Sym::RIGHT_SHL => library("_right_lshift", 1),
        Sym::RIGHT_SHR => library("_right_rshift", 1),
        Sym::RIGHT_DIVMOD => library("_right_divmod", 1),
        Sym::CHANGE_ADD => library("_add_in_place", 1),
        Sym::CHANGE_MUL => library("_multiply_in_place", 1),
        Sym::CHANGE_OR => library("_or_in_place", 1),
        Sym::CHANGE_AND => library("_and_in_place", 1),
        Sym::CHANGE_SUB => library("_subtract_in_place", 1),
        Sym::CHANGE_XOR => library("_xor_in_place", 1),
        Sym::DIVMOD => library("divmod", 1),
        Sym::BUFFER => library("_buffer_of", 1),
        _ => {
            use CompareOp::*;
            let compare = [Eq, Ne, Lt, Le, Gt, Ge].into_iter().find(|&op| Sym::comparison(op) == name);
            let compare = compare.map(Does::Compare);
            let is_it = |op: &BinaryOp| Sym::binary(*op, Side::Left) == name;
            let does = compare.or_else(|| BinaryOp::ALL.into_iter().find(is_it).map(Does::Binary));
            does.map(|does| (does, 1..=1))
        }
    }
}

impl Checker<'_, '_> {
    /// The call of such a method, if every value with this type has it and some are of a built-in type.
    pub(crate) fn spelled(&mut self, id: ExprId, ty: Ty, name: Sym, args: &[Arg]) -> Option<Ty> {
        let text = self.tree.symbols.name(name);
        let is_changed = matches!(name, Sym::SET_ITEM | Sym::DELETE_ITEM | Sym::CHANGE_ADD | Sym::CHANGE_MUL);
        // The library has its own functions for a `bytearray` that changes.
        let is_bytes = self.out.known.kind(ty) == Some(Kind::ByteArray);
        if !text.starts_with("__") || ty == Ty::Unknown || is_changed && is_bytes {
            return None;
        }
        let known = &self.out.known;
        let has_it = |&ty: &Ty| match ty {
            Ty::Class(_) => known.special(ty, name).is_some(),
            Ty::Each(_) => matches!(name, Sym::NEXT | Sym::ITER),
            _ => {
                let builtin = self.out.known.builtin_of(ty).map(Builtin::name);
                builtin.and_then(listed::of_type).is_some_and(|all| all.contains(&text))
            }
        };
        if !known.alternatives(ty).iter().all(has_it) {
            return None;
        }
        let values: Vec<ExprId> = args.iter().map(|arg| arg.value).collect();
        let types: Vec<Ty> = values[1..].iter().map(|&value| self.value(value)).collect();
        if types.contains(&Ty::Unknown) {
            return Some(Ty::Unknown);
        }
        let is_plain = |arg: &Arg| arg.name.is_none() && !matches!(self.tree[arg.value], Expr::Spread(_));
        let does = does(name).filter(|(_, count)| count.contains(&types.len()) && args.iter().all(is_plain));
        let Some((does, _)) = does else {
            return Some(self.not_spelled(id, format!("this call of `{text}` of {} is", self.a(ty))));
        };
        let is_answered = match does {
            Does::Binary(_) => self.answers(ty, types[0], false),
            Does::Compare(_) => self.answers(ty, types[0], true),
            // Both sides of `&` can be a `bool`, and then so is the result.
            Does::Library(name) if name.starts_with("_right_") => {
                if !ty.is_number() || ty == Ty::Bool && types[0] == Ty::Bool {
                    return Some(self.not_spelled(id, format!("`{text}` of {} is", self.a(ty))));
                }
                self.answers(ty, types[0], false)
            }
            Does::Library("_multiply") if self.out.known.builtin_of(ty) == Some(Builtin::Tuple) => {
                return Some(self.not_spelled(id, format!("`{text}` of {} is", self.a(ty))));
            }
            _ => true,
        };
        if !is_answered {
            let what = "a call that only returns `NotImplemented` is";
            return Some(self.not_spelled(id, what.to_string()));
        }
        let becomes = match does {
            Does::Unary(op) => Expr::Unary(op, values[0]),
            Does::Binary(op) => Expr::Binary(op, values[0], values[1]),
            Does::Compare(op) => Expr::Compare(op, values[0], values[1]),
            Does::Item => Expr::Item { object: values[0], index: values[1] },
            Does::BuiltIn(builtin) => {
                self.becomes_call_to(id, Sym::of(builtin), Some(&values));
                return Some(Ty::Unknown);
            }
            Does::Library(name) => {
                let file = if name == "_buffer_of" { Source::VALUES } else { Source::FUNCTIONS };
                return self.becomes_library_call_with(id, name, file, &values);
            }
        };
        self.lessons.replies.push(Reply::Becomes(id, becomes));
        self.lessons.is_new = true;
        Some(Ty::Unknown)
    }

    fn not_spelled(&mut self, id: ExprId, what: String) -> Ty {
        self.report(Diagnostic::unsupported(&what, self.tree.span(id)));
        Ty::Unknown
    }

    /// Whether the method of an operator gives something else than `NotImplemented`, or raises an
    /// exception like the operator does.
    fn answers(&self, left: Ty, right: Ty, is_compare: bool) -> bool {
        let known = &self.out.known;
        let answers = |left: Ty, right: Ty| match left {
            Ty::Int | Ty::Bool => matches!(right, Ty::Int | Ty::Bool),
            Ty::Float => right.is_number(),
            Ty::Class(_) => true,
            _ if known.is_complex(left) => right.is_number() || known.is_complex(right),
            Ty::Str => !is_compare || right == Ty::Str,
            _ => match (known.kind(left), known.kind(right)) {
                (Some(Kind::List | Kind::Tuple | Kind::Bytes | Kind::ByteArray), _) if !is_compare => true,
                (Some(Kind::Bytes | Kind::ByteArray), Some(Kind::Bytes | Kind::ByteArray)) => true,
                (left, right) => left == right,
            },
        };
        let right = known.alternatives(right);
        known.alternatives(left).iter().all(|&left| right.iter().all(|&right| answers(left, right)))
    }
}
