//! Checks the compiler's own work: the rules of the IR. Only debug builds call this.

use crate::{Binary, Block, End, Function, Layout, Op, Order, Part, Shape, Signature, Type, Unary, Val};

/// Panics with the function's text if it breaks a rule.
pub fn verify(f: &Function, signatures: &[Signature], layouts: &[Layout]) {
    let mut home = vec![Block(0); f.ops.len()];
    for block in f.all_blocks() {
        f.params(block).chain(f.body(block)).for_each(|v| home[v.0 as usize] = block);
    }
    let check = Check { f, signatures, layouts, home };
    for block in f.all_blocks() {
        f.params(block).for_each(|p| check.rule(f.op(p) == Op::Param, p, "a parameter must come from outside"));
        f.body(block).for_each(|v| check.op(v));
        check.end(block);
    }
}

struct Check<'f> {
    f: &'f Function,
    signatures: &'f [Signature],
    layouts: &'f [Layout],
    home: Vec<Block>,
}

impl Check<'_> {
    fn rule(&self, holds: bool, v: Val, rule: &str) {
        assert!(holds, "%{}: {rule}\n\n{}", v.0, self.f);
    }

    /// Whether every path to `block` goes through `parent`.
    fn dominates(&self, parent: Block, mut block: Block) -> bool {
        while block > parent {
            block = self.f.block(block).parent;
        }
        block == parent
    }

    fn usable(&self, v: Val, block: Block, user: Val) {
        let home = self.home[v.0 as usize];
        self.rule(self.dominates(home, block) && (home != block || v < user), user, "a value is used before it exists");
    }

    /// A function that only reads a list also takes a tuple of any length, which has the same
    /// layout.
    fn can_read(&self, wanted: Type, given: Type) -> bool {
        let (Type::Ref(wanted), Type::Ref(given)) = (wanted, given) else { return false };
        let layout = |shape: Shape| self.layouts.get(shape.0 as usize);
        // Lists of objects of a subclass have the same layout too, and so do lists of anything that
        // can be called, where functions are expected.
        let root = |ty: Type| match ty {
            Type::Ref(shape) => match layout(shape) {
                Some(Layout::Class { root, .. }) => Some(root),
                _ => None,
            },
            _ => None,
        };
        let is_like = |a, b| root(b).is_some() && (root(a) == root(b) || self.f.is_mixed(a));
        match (layout(wanted), layout(given)) {
            (Some(Layout::List(a)), Some(Layout::List(b) | Layout::Row(b))) => a == b || is_like(*a, *b),
            _ => false,
        }
    }

    fn op(&self, v: Val) {
        let (f, ty) = (self.f, self.f.ty(v));
        f.uses(f.op(v), |used| self.usable(used, self.home[v.0 as usize], v));
        let same = |a, b| f.ty(a) == f.ty(b);
        let is_ref = |v| f.ty(v).is_ref();
        let fits = |wanted: &[Type], args: &[Val]| {
            wanted.len() == args.len()
                && wanted.iter().zip(args).all(|(&ty, &a)| self.takes(ty, f.ty(a)) || self.can_read(ty, f.ty(a)))
        };
        let is_kept = |ty: Type| matches!(ty, Type::Int | Type::Float | Type::Bool | Type::Ref(_));
        let holds = match f.op(v) {
            Op::Param => false,
            Op::Int(_) => ty == Type::Int,
            Op::Float(_) => ty == Type::Float,
            Op::Bool(_) => ty == Type::Bool,
            Op::Huge(text) => matches!(ty, Type::Int | Type::Word) && (text as usize) < f.texts.len(),
            Op::Whole(_) => ty.is_ref(),
            Op::Text(text) => ty == Type::Text && (text as usize) < f.texts.len(),
            Op::Table(table) => ty == Type::Address && (table as usize) < f.tables.len(),
            Op::Taken(_) => ty != Type::Nothing,
            Op::Binary(op, a, b) => match op {
                Binary::Ratio | Binary::Quotient => (f.ty(a), f.ty(b), ty) == (Type::Int, Type::Int, Type::Float),
                Binary::Add | Binary::Sub | Binary::Mul | Binary::Div => same(a, b) && same(a, v) && ty != Type::Bool,
                Binary::And | Binary::Or | Binary::Xor => same(a, b) && same(a, v) && ty != Type::Float,
                _ => same(a, b) && same(a, v) && ty == Type::Int,
            },
            Op::Unary(op, a) => {
                let wanted = match op {
                    Unary::IntToFloat => (Type::Int, Type::Float),
                    Unary::BoolToInt => (Type::Bool, Type::Int),
                    Unary::Not => (Type::Bool, Type::Bool),
                    Unary::Negate => (Type::Float, Type::Float),
                    Unary::Absolute => (ty, ty),
                    Unary::CheckedAbsolute | Unary::BitLength | Unary::BitCount => (Type::Int, Type::Int),
                    Unary::CheckedTruncate | Unary::Truncate => (Type::Float, Type::Int),
                    Unary::Nearest | Unary::Floor => (Type::Float, Type::Float),
                    Unary::IntToWord => (Type::Int, Type::Word),
                    Unary::WordToInt => (Type::Word, Type::Int),
                    Unary::IsSmall => (Type::Word, Type::Bool),
                    Unary::Root => (Type::Float, Type::Float),
                    Unary::Moved => (if ty.is_ref() { ty } else { Type::Nothing }, ty),
                    Unary::Known => (if ty.is_ref() && is_ref(a) { f.ty(a) } else { Type::Nothing }, ty),
                };
                (f.ty(a), ty) == wanted
            }
            Op::Compare(order, a, b) if is_ref(a) => is_ref(b) && matches!(order, Order::Eq | Order::Ne),
            Op::Compare(order, a, b) => {
                let is_equality = matches!(order, Order::Eq | Order::Ne);
                let is_number = f.ty(a) != Type::Bool || is_equality;
                same(a, b) && ty == Type::Bool && is_number && !matches!(f.ty(a), Type::Value(_))
            }
            Op::CompareMixed(_, a, b) => (f.ty(a), f.ty(b), ty) == (Type::Int, Type::Float, Type::Bool),
            Op::Select(test, a, b) => f.ty(test) == Type::Bool && ty.takes(f.ty(a)) && ty.takes(f.ty(b)),
            Op::Check(test, ..) => f.ty(test) == Type::Bool && ty == Type::Nothing,
            Op::Load(_) => ty != Type::Nothing,
            Op::Store(_, a) => f.ty(a) != Type::Nothing && ty == Type::Nothing,
            Op::Call(callee, args) => {
                let signature = &self.signatures[callee as usize];
                let agrees = |(&v, &ty): (&Val, &Type)| f.is_handed_over(f.ty(v)) == f.is_handed_over(ty);
                signature.returns.unwrap_or(Type::Nothing) == ty
                    && fits(&signature.params, f.list(args))
                    && f.list(args).iter().zip(&signature.params).all(agrees)
            }
            Op::Wide(callee, args, _) => {
                let signature = &self.signatures[callee as usize];
                let word = |&ty: &Type| if ty == Type::Int { Type::Word } else { ty };
                let params: Vec<Type> = signature.params.iter().map(word).collect();
                signature.returns.unwrap_or(Type::Nothing) == ty && fits(&params, f.list(args))
            }
            Op::Runtime(routine, args) => routine.returns().takes(ty) && fits(routine.params(), f.list(args)),
            Op::Null => ty == Type::Address || ty.is_ref(),
            Op::Get(object, _) => is_ref(object) && is_kept(ty),
            Op::Set(object, _, a) => is_ref(object) && is_kept(f.ty(a)) && ty == Type::Nothing,
            Op::Part(part, list) => is_ref(list) && ty == if part == Part::Items { Type::Address } else { Type::Int },
            Op::SetLength(list, length) => is_ref(list) && (f.ty(length), ty) == (Type::Int, Type::Nothing),
            Op::At(items, index, _) => (f.ty(items), f.ty(index)) == (Type::Address, Type::Int) && is_kept(ty),
            Op::Put(items, index, a, _) => {
                (f.ty(items), f.ty(index), ty) == (Type::Address, Type::Int, Type::Nothing) && is_kept(f.ty(a))
            }
            Op::Within(index, length) => (f.ty(index), f.ty(length), ty) == (Type::Int, Type::Int, Type::Bool),
            Op::Print(text) => (text as usize) < f.texts.len(),
            Op::Give(_, a) => is_kept(f.ty(a)) && ty == Type::Nothing,
            Op::Extra(_) => is_kept(ty),
            Op::Failed(a) => ty == Type::Bool && a < v && !f.op(a).is_constant(),
            Op::Group(_) | Op::Field(..) => false,
            Op::Gone => true,
        };
        self.rule(holds, v, "the types don't fit");
    }

    /// Whether a value can be used where another type is expected. A mixed type takes every object,
    /// and the checker has made sure that only the right ones get there.
    fn takes(&self, wanted: Type, have: Type) -> bool {
        wanted.takes(have) || self.f.is_mixed(wanted) && have.is_ref()
    }

    fn end(&self, block: Block) {
        let f = self.f;
        let last = Val(f.ops.len() as u32);
        let end = f.block(block).end;
        assert!(end != End::Open, "b{} isn't finished\n\n{f}", block.0);
        match end {
            End::Branch(test, ..) => {
                self.usable(test, block, last);
                assert!(f.ty(test) == Type::Bool, "b{} tests something that isn't a bool\n\n{f}", block.0);
            }
            End::Return(value) => {
                let fits = match (value, f.returns) {
                    (Some(value), Some(wanted)) => self.takes(wanted, f.ty(value)),
                    (value, wanted) => value.is_none() && wanted.is_none(),
                };
                assert!(fits, "b{} returns the wrong type\n\n{f}", block.0);
            }
            _ => {}
        }
        for target in end.targets() {
            let args = f.list(target.args);
            args.iter().for_each(|&a| self.usable(a, block, last));
            let fits = args.iter().zip(f.params(target.block)).all(|(&a, p)| self.takes(f.ty(p), f.ty(a)));
            let count = f.block(target.block).params as usize;
            assert!(fits && args.len() == count, "b{} passes the wrong values\n\n{f}", block.0);
            let parent = f.block(target.block).parent;
            assert!(self.dominates(parent, block), "b{} skips b{}\n\n{f}", block.0, parent.0);
        }
    }
}
