//! The syntax tree.
//!
//! Two orders make it fast to use. An expression comes right after its parts, so types
//! can be worked out by walking the list once, without recursion. A statement comes
//! right before its body and knows where that ends, so a function's statements are one
//! slice.

use crate::{Builtin, Generic, Sym, Symbols, TypeParam};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::num::NonZeroU32;
use std::ops::{Index, Range};
use std::sync::OnceLock;
use typhon_base::{Diagnostic, Source, Span};

/// An expression. Never zero, so an `Option<ExprId>` is no larger.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ExprId(NonZeroU32);

impl ExprId {
    /// Where there is no expression. The parser never gives this number to a real one.
    pub const PLACEHOLDER: ExprId = ExprId(NonZeroU32::MIN);

    pub fn new(index: usize) -> ExprId {
        ExprId(NonZeroU32::new(index as u32).expect("the first expression is a placeholder"))
    }

    #[inline]
    pub fn index(self) -> usize {
        self.0.get() as usize
    }
}

/// A statement.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Debug)]
pub struct StmtId(pub u32);

/// A run of entries in one of the tree's side lists.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct List {
    pub start: u32,
    pub len: u32,
}

impl List {
    pub fn range(self) -> Range<usize> {
        self.start as usize..(self.start + self.len) as usize
    }
}

/// A name and where it stands.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Name {
    pub sym: Sym,
    pub at: u32,
}

/// What fills a format.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filler {
    /// The arguments of `.format`.
    Arguments,
    /// `%` with a single value, which can be a tuple or a dictionary. The format is the first of
    /// the values in the list, in case that only a running program knows what it gets.
    Whole,
    /// `%` with a tuple that is written out. The format comes first too.
    Parts,
}

impl Tree<'_> {
    /// The classes after `except`. A name for several of them stands for what the only statement
    /// that sets it says.
    pub fn handled(&self, classes: ExprId) -> Vec<ExprId> {
        let several = match self[classes] {
            Expr::Name(name) => self.only_set(name).map_or(classes, |(_, value)| value),
            _ => classes,
        };
        match self[several] {
            Expr::Tuple(items) => self.items[items.range()].to_vec(),
            _ => vec![classes],
        }
    }

    /// Where a single statement sets a name, and to what.
    pub fn only_set(&self, name: Sym) -> Option<(Name, ExprId)> {
        let find = || {
            let mut single = HashMap::new();
            for (place, value) in self.stmts.iter().filter_map(|stmt| stmt.kind.sets()) {
                let is_only = |value| Some((place, value));
                single.entry(place.sym).and_modify(|set| *set = None).or_insert_with(|| value.and_then(is_only));
            }
            single
        };
        *self.set_once.get_or_init(find).get(&name)?
    }

    /// What stands in the parentheses of a call.
    pub fn given_in(&self, call: ExprId) -> &[Arg] {
        match self[call] {
            Expr::Call { args, .. } => &self.args[args.range()],
            Expr::Method { args, .. } | Expr::Apply(args) => &self.args[args.range()][1..],
            _ => &[],
        }
    }

    /// Whether a format could be read only by a running program. What stands where a width or a
    /// precision can be is most likely a number.
    pub fn may_be_text(&self, format: ExprId) -> bool {
        let Expr::Join(parts) = self[format] else { return false };
        let parts = &self.items[parts.range()];
        let text = |part: Option<&ExprId>| match part.map(|&part| self[part]) {
            Some(Expr::Str(text)) => &*self.texts[text as usize],
            _ => "",
        };
        parts.iter().enumerate().any(|(at, &part)| match self[part] {
            Expr::Str(_) => false,
            Expr::Show { how: Conversion::None, format: None, .. } => {
                let before = text(at.checked_sub(1).and_then(|at| parts.get(at)));
                let after = text(parts.get(at + 1));
                !before.ends_with(['<', '>', '^', '=', '.', '0', '+', ' ', '#']) && !after.starts_with('.')
            }
            _ => true,
        })
    }
}

/// 16 bytes, so four of them share a cache line.
#[derive(Clone, Copy, Debug)]
pub enum Expr {
    Int(u64),
    /// A whole number that needs more than 64 bits, as one of [`Tree::texts`].
    HugeInt(u32),
    Float(f64),
    Bool(bool),
    NoneValue,
    /// An index into [`Tree::texts`].
    Str(u32),
    /// `b"..."`: the same, where each character stands for the byte with its number.
    Bytes(u32),
    /// An f-string: a list in [`Tree::items`] of [`Expr::Str`] and [`Expr::Show`].
    Join(List),
    /// `"..." % values` and `"...".format(values)`: a list in [`Tree::items`]. The first
    /// `values` entries are computed before anything is written, and the others are the pieces,
    /// as in an f-string. Those refer to the values.
    Fill {
        items: List,
        values: u32,
        by: Filler,
    },
    /// The value for one of the `count` places in a format with `%`: a part of a tuple, and
    /// anything else as a whole.
    Operand {
        of: ExprId,
        index: u16,
        count: u16,
    },
    /// `{value!r:format}` in an f-string. The format is a `Str` or a `Join`.
    Show {
        value: ExprId,
        how: Conversion,
        format: Option<ExprId>,
    },
    Name(Sym),
    /// `__name__ == "__main__"`, which is always true because Typhon runs programs.
    IsMain,
    /// `__place__`, which only the library writes, as a default: where the call is.
    Place,
    Unary(UnaryOp, ExprId),
    Binary(BinaryOp, ExprId, ExprId),
    /// `a and b and c`: a list in [`Tree::items`].
    And(List),
    Or(List),
    Compare(CompareOp, ExprId, ExprId),
    /// `a < b < c`: a list in [`Tree::links`]. The first link has no meaningful operator.
    Chain(List),
    IfElse {
        test: ExprId,
        then: ExprId,
        other: ExprId,
    },
    /// A call by name. The arguments are in [`Tree::args`], named ones last.
    Call {
        callee: Sym,
        args: List,
    },
    /// `object.name(...)`, with the object as the first argument.
    Method {
        name: Sym,
        args: List,
    },
    /// `object.name`
    Attribute {
        object: ExprId,
        name: Sym,
    },
    /// `object[index]`
    Item {
        object: ExprId,
        index: ExprId,
    },
    /// `[a, b, c]`: a list in [`Tree::items`].
    List(List),
    /// `{a: b, c: d}`: a list in [`Tree::items`], with each value after its key.
    Dict(List),
    /// `{a, b, c}`: a list in [`Tree::items`].
    Set(List),
    /// `a, b, c`: a list in [`Tree::items`].
    Tuple(List),
    /// One of `count` parts of a value that was computed before, as in `a, b = value`.
    Part {
        of: ExprId,
        index: u16,
        count: u16,
    },
    /// The same for `a, *b, c = value`, which can have more parts than `least`. Those after the
    /// star count from the end: -1 is the last one.
    PartOfMany {
        of: ExprId,
        index: i16,
        least: u16,
    },
    /// All parts but `before` at the start and `after` at the end, as a list.
    OtherParts {
        of: ExprId,
        before: u16,
        after: u16,
    },
    /// Gives a name to a part of an item in a comprehension.
    Bind {
        target: Name,
        value: ExprId,
    },
    /// `(target := value)`. A [`StmtKind::Named`] in the statement around it has the same target.
    SetName {
        target: Name,
        value: ExprId,
    },
    /// A name in a pattern: the same, but always true.
    Take {
        target: Name,
        value: ExprId,
    },
    /// Whether a value has the form that a pattern wants.
    Fits {
        value: ExprId,
        how: Fit,
        parts: u16,
    },
    /// `for target in items` in a comprehension. What the target is used for comes after this.
    Each {
        target: Name,
        items: ExprId,
    },
    /// `item for target in items if test`, and what comes of that.
    Comprehension {
        gives: Gives,
        each: ExprId,
        test: Option<ExprId>,
        item: ExprId,
    },
    /// `start:stop:step` between brackets: three entries in [`Tree::items`]. `None` stands
    /// for those that are left out.
    Slice(List),
    /// `*items` in a call, a list or a set, and `**items` in a dictionary, where it stands for
    /// both a key and its value.
    Spread(ExprId),
    /// A call of any value, which comes right before the arguments.
    Apply(List),
    /// Stops the function until somebody goes on with it.
    Pause {
        how: Pause,
        value: ExprId,
    },
    /// Everything from here to this expression belongs to a function inside of the code.
    Skip(ExprId),
    /// An object that can be called: one of [`Tree::functions`], with everything that it takes
    /// along. For each default that isn't constant, there are its first expression and itself in
    /// [`Tree::items`].
    Closure {
        function: u32,
        defaults: List,
    },
}

/// Why a function stops, and what it goes on with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Pause {
    /// `yield value`, which gives back what somebody sends.
    Yield,
    /// `yield from items`, which gives back what those return in the end.
    From,
    /// `await value`
    Await,
    /// The items of an `async for`. The loop waits for each of them.
    Items,
}

/// How a value becomes text.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Conversion {
    /// Whatever its format says.
    None,
    /// `str(value)`
    Str,
    /// `repr(value)`
    Repr,
    /// `ascii(value)`
    Ascii,
    /// `%d`, which leaves out what comes after the point.
    Whole,
    /// `%x`, `%f` and the like, which want a number too.
    Number,
}

/// The name of the variable for what `map`, `filter` or a `key` gives to its function.
pub const EACH_ITEM: &str = "each item";

/// What a comprehension makes of its items.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Gives {
    List,
    Set,
    /// Its item is a tuple of a key and a value.
    Dict,
    /// It gives them away one by one, to the function around it.
    Each(Way),
    /// A list for as many variables, which fails right when there are more. With 0, any number
    /// is fine.
    Parts(Way, u8),
    /// The item of the comprehension around it goes over these.
    Inner,
}

/// Which code of its own a comprehension has that gives its items away one by one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Way {
    /// A function that Python calls `<genexpr>`.
    Generator,
    /// None, as with `map` and `filter`.
    Calls,
    /// What it computes for each item is a `lambda`.
    Lambda,
}

impl Expr {
    /// The name whose value it reads: `name`, or what `name(...)` calls.
    pub fn reads(self) -> Option<Sym> {
        match self {
            Expr::Name(name) | Expr::Call { callee: name, .. } => Some(name),
            _ => None,
        }
    }

    /// The same expression, if its parts have moved.
    pub(crate) fn moved(self, to: impl Fn(ExprId) -> ExprId) -> Expr {
        match self {
            Expr::Unary(op, a) => Expr::Unary(op, to(a)),
            Expr::Binary(op, a, b) => Expr::Binary(op, to(a), to(b)),
            Expr::Compare(op, a, b) => Expr::Compare(op, to(a), to(b)),
            Expr::IfElse { test, then, other } => Expr::IfElse { test: to(test), then: to(then), other: to(other) },
            Expr::Attribute { object, name } => Expr::Attribute { object: to(object), name },
            Expr::Item { object, index } => Expr::Item { object: to(object), index: to(index) },
            Expr::Each { target, items } => Expr::Each { target, items: to(items) },
            Expr::Part { of, index, count } => Expr::Part { of: to(of), index, count },
            Expr::Operand { of, index, count } => Expr::Operand { of: to(of), index, count },
            Expr::PartOfMany { of, index, least } => Expr::PartOfMany { of: to(of), index, least },
            Expr::OtherParts { of, before, after } => Expr::OtherParts { of: to(of), before, after },
            Expr::Show { value, how, format } => Expr::Show { value: to(value), how, format: format.map(to) },
            Expr::Bind { target, value } => Expr::Bind { target, value: to(value) },
            Expr::SetName { target, value } => Expr::SetName { target, value: to(value) },
            Expr::Take { target, value } => Expr::Take { target, value: to(value) },
            Expr::Fits { value, how, parts } => Expr::Fits { value: to(value), how, parts },
            Expr::Spread(items) => Expr::Spread(to(items)),
            Expr::Pause { how, value } => Expr::Pause { how, value: to(value) },
            Expr::Skip(end) => Expr::Skip(to(end)),
            Expr::Comprehension { gives, each, test, item } => {
                Expr::Comprehension { gives, each: to(each), test: test.map(&to), item: to(item) }
            }
            // The rest has no parts, or has them in a list.
            expr => expr,
        }
    }
}

/// What a pattern asks about a value as a whole.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Fit {
    /// It is a sequence with this many parts.
    Exactly,
    /// It is a sequence with this many parts or more.
    AtLeast,
    Mapping,
}

/// Expressions that only run if a test before them had a certain answer, such as the
/// right side of an `and`.
#[derive(Clone, Copy, Debug)]
pub struct Guard {
    /// The first of these expressions, and the last one.
    pub from: ExprId,
    pub to: ExprId,
    pub test: ExprId,
    pub holds: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum UnaryOp {
    Neg,
    Pos,
    Invert,
    Not,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    /// `@`, which no built-in type has.
    MatMul,
    /// `divmod(a, b)`, if one of them has a method for it.
    DivMod,
}

impl BinaryOp {
    pub const ALL: [BinaryOp; 14] = {
        use BinaryOp::*;
        [Add, Sub, Mul, Div, FloorDiv, Mod, Pow, And, Or, Xor, Shl, Shr, MatMul, DivMod]
    };

    pub fn is_of_bits(self) -> bool {
        matches!(self, BinaryOp::And | BinaryOp::Or | BinaryOp::Xor | BinaryOp::Shl | BinaryOp::Shr)
    }

    /// Whether two sets have it.
    pub fn is_of_sets(self) -> bool {
        matches!(self, BinaryOp::And | BinaryOp::Or | BinaryOp::Xor | BinaryOp::Sub)
    }

    pub fn symbol(self) -> &'static str {
        ["+", "-", "*", "/", "//", "%", "**", "&", "|", "^", "<<", ">>", "@", "divmod"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum CompareOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Is,
    IsNot,
    In,
    NotIn,
}

impl CompareOp {
    /// What `a < b` asks `b`.
    pub fn turned(self) -> CompareOp {
        match self {
            CompareOp::Lt => CompareOp::Gt,
            CompareOp::Le => CompareOp::Ge,
            CompareOp::Gt => CompareOp::Lt,
            CompareOp::Ge => CompareOp::Le,
            same => same,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Arg {
    pub name: Option<Name>,
    pub value: ExprId,
}

#[derive(Clone, Copy, Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    /// The next statement after this one and everything inside it.
    pub end: StmtId,
}

/// The body of a block statement starts right after it. `other` is where its `else`
/// starts, or its end if there is none.
#[derive(Clone, Copy, Debug)]
pub enum StmtKind {
    Assign {
        target: Name,
        value: ExprId,
    },
    /// The next target of `a = b = value`. The value isn't computed again.
    AssignSame {
        target: Name,
        value: ExprId,
    },
    Declare {
        target: Name,
        ty: ExprId,
        value: Option<ExprId>,
    },
    Update {
        target: Name,
        op: BinaryOp,
        value: ExprId,
    },
    // The same for an attribute or an item instead of a variable.
    Put {
        place: ExprId,
        value: ExprId,
    },
    PutSame {
        place: ExprId,
        value: ExprId,
    },
    /// Sets several places with one assignment. Each is a statement inside of this one, and
    /// their values are all computed before the first one is set. If those are parts of a
    /// `value`, that comes before them.
    Together {
        value: Option<ExprId>,
    },
    /// Does nothing: an expression in the statement around this one sets the variable.
    Named {
        target: Name,
        value: ExprId,
    },
    /// `self.name: ty = value`
    PutTyped {
        place: ExprId,
        ty: ExprId,
        value: Option<ExprId>,
    },
    Change {
        place: ExprId,
        op: BinaryOp,
        value: ExprId,
    },
    /// `del place`
    Delete(ExprId),
    /// `del name`: from here on, the variable isn't set.
    Forget(Name),
    /// `global name`: the function sets the variable of the module.
    Global(Name),
    /// `nonlocal name`: the function sets the variable of the function around it.
    Nonlocal(Name),
    If {
        test: ExprId,
        other: StmtId,
    },
    While {
        /// The first expression of the test.
        from: u32,
        test: ExprId,
        other: StmtId,
    },
    For {
        target: Name,
        items: ExprId,
        other: StmtId,
    },
    /// The body comes first, then one [`StmtKind::Except`] after the other from `handlers` on,
    /// then the `else`, and from `last` on the `finally`.
    Try {
        handlers: StmtId,
        other: StmtId,
        last: StmtId,
    },
    /// `except classes as name`, with its body inside. The name is one that nobody can use
    /// outside of it.
    Except {
        classes: Option<ExprId>,
        name: Option<Name>,
    },
    /// The whole `finally` of a `with`: calls the manager's `__exit__` in one of two ways. The
    /// second one has the exception, and can say that it is dealt with.
    Leave {
        error: Name,
        left: ExprId,
        raised: ExprId,
    },
    /// Without a value, the exception that is being handled goes on.
    Raise {
        value: Option<ExprId>,
        cause: Option<ExprId>,
    },
    Return(Option<ExprId>),
    /// Hands a value to the loop that goes over what the function gives.
    Yield(ExprId),
    Assert {
        test: ExprId,
        message: Option<ExprId>,
    },
    Expr(ExprId),
    /// An index into [`Tree::functions`].
    Def(u32),
    /// An index into [`Tree::classes`].
    Class(u32),
    Break,
    Continue,
    Pass,
}

impl StmtKind {
    /// The variable that a statement sets, and to what if that is one expression.
    /// A declaration without a value sets nothing.
    pub fn sets(self) -> Option<(Name, Option<ExprId>)> {
        match self {
            StmtKind::Assign { target, value } | StmtKind::AssignSame { target, value } => Some((target, Some(value))),
            StmtKind::Declare { target, value: Some(value), .. } => Some((target, Some(value))),
            StmtKind::Update { target, .. } | StmtKind::For { target, .. } => Some((target, None)),
            StmtKind::Named { target, .. } | StmtKind::Forget(target) => Some((target, None)),
            StmtKind::Except { name, .. } => name.map(|name| (name, None)),
            _ => None,
        }
    }

    /// What a `:=` around this point sets.
    pub fn named(self) -> Option<Name> {
        if let StmtKind::Named { target, .. } = self { Some(target) } else { None }
    }

    /// Whether an exception can start here, apart from failures and calls.
    pub fn can_raise(&self) -> bool {
        matches!(self, StmtKind::Raise { .. } | StmtKind::Assert { message: Some(_), .. } | StmtKind::Leave { .. })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Param {
    pub name: Name,
    pub ty: Option<ExprId>,
    pub default: Option<ExprId>,
    pub given: Given,
}

/// How a call gives a parameter its argument.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Given {
    #[default]
    ByPlaceOrName,
    ByPlace,
    ByName,
    /// `*args`: all arguments without a name that are left.
    Rest,
    /// `*args: *Ts`: the same, but each of them has a type of its own.
    Parts,
    /// `**options`: all arguments with a name that are left.
    Others,
    /// `*args: P.args, **kwargs: P.kwargs`: one for each parameter of the function that `P`
    /// comes from.
    All,
    /// An attribute that a data class sets by itself, so nobody can give it.
    Never,
    /// The place of the call, for a function that warns about its caller. Every call gives its own.
    Here,
}

impl Param {
    /// Whether it gets any number of arguments, also none.
    pub fn takes_many(&self) -> bool {
        matches!(self.given, Given::Rest | Given::Parts | Given::Others)
    }

    /// Whether an argument can have its name.
    pub fn takes_name(&self) -> bool {
        matches!(self.given, Given::ByPlaceOrName | Given::ByName)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Function {
    pub name: Name,
    /// A list in [`Tree::params`].
    pub params: List,
    pub returns: Option<ExprId>,
    /// Which one of [`Tree::modules`] it is in.
    pub file: u32,
    /// From `def` to the colon.
    pub header: Span,
    pub body: (StmtId, StmtId),
    /// The first expression of the body, and the one after its last.
    pub exprs: (u32, u32),
    /// The class that it is a method of.
    pub class: Option<u32>,
    /// Whether it has a `yield`.
    pub yields: bool,
    pub kind: MethodKind,
    pub remarks: Remarks,
    /// Defaults in [`Tree::shared`]. Their statements come right before the body.
    pub defaults: List,
    /// The class of its objects, if it is used as a value.
    pub object: Option<u32>,
    pub inner: Option<Inner>,
    /// If it has type parameters, its place in [`Tree::generics`].
    pub generic: Option<u32>,
    /// Its own variables that functions inside of it share with it, as a list in
    /// [`Tree::taken`].
    pub cells: List,
}

impl Class {
    pub fn is_enum(&self) -> bool {
        self.members > 0 || self.is_open
    }

    /// Whether `f"{member:>10}"` takes the text of a member, and only the enums below this one
    /// know that text.
    pub fn is_shown_first(&self) -> bool {
        self.is_open && !matches!(self.like, Like::Int { is_plain: true } | Like::Text { is_plain: true })
    }
}

impl Function {
    /// Whether it sets up the objects of a class.
    pub fn is_init(&self) -> bool {
        self.class.is_some() && self.name.sym == Sym::DUNDER_INIT
    }

    /// Whether it makes the object for `async with` of what `@asynccontextmanager` is written at.
    pub fn makes_manager(&self) -> bool {
        self.remarks.is_async_manager && !self.yields
    }
}

/// What is special about a function inside of other code, and about a `lambda`. Its first
/// parameter is the object that has everything it takes along.
#[derive(Clone, Copy, Debug)]
pub struct Inner {
    /// The function around it, or `None` in the code of a module.
    pub outer: Option<u32>,
    /// The variables that it takes along, as a list in [`Tree::taken`].
    pub taken: List,
    pub is_lambda: bool,
    /// Whether nothing else is ever in the variable with its name.
    pub is_alone: bool,
}

/// A variable that a function shares with one inside of it.
#[derive(Clone, Copy, Debug)]
pub struct Taken {
    pub name: Name,
    /// If it can change later, the class of the object that holds its value for all of them.
    pub cell: Option<u32>,
}

/// What a class or a method says about itself.
#[derive(Clone, Copy, Default, Debug)]
pub struct Remarks {
    /// `@abstractmethod`: every class that has objects defines its own.
    pub is_abstract: bool,
    /// It is abstract, and has code that a class below can run with `super()`.
    pub has_code: bool,
    /// `@final`: no class below replaces it.
    pub is_final: bool,
    /// `@override`: it replaces one of a base.
    pub is_override: bool,
    /// It stands for the routine of the runtime that has its name.
    pub is_native: bool,
    /// Nobody wrote it, so tracebacks don't show it.
    pub is_hidden: bool,
    /// It is the `__hash__` of a class whose objects have none.
    pub is_unhashed: bool,
    /// The name in `operator` of the function that it stands for.
    pub operator: Option<&'static str>,
    /// All that this one of the library does is to say that it isn't supported yet.
    pub is_refused: bool,
    /// It has the name of the function before it, and takes other types. Only the library does
    /// that.
    pub is_version: bool,
    /// It belongs to a base of an enum, where the same code stands for all others too.
    pub is_again: bool,
    /// Whether it is there for one `@overload` of what somebody wrote.
    pub is_overload: bool,
    /// `-> NoReturn`: only an exception gets out of it.
    pub never_ends: bool,
    /// `@wraps(other)`: its `__name__` is the one of another function, and so is the rest that is in
    /// [`Detail::ALL`], if somebody asks for it. Variables of the module have them, or if the
    /// function is inside another one, it takes them along after its defaults.
    pub renamed: [Option<Sym>; 4],
    /// It only calls what a decorator made of this function, which was a method.
    pub forwards: Option<u32>,
    /// It takes what another function takes, and does more with that than pass it on.
    pub sees_call: bool,
    /// Somebody wrote `setUp` in a class with tests, and not `__init__`.
    pub is_set_up: bool,
    /// `@contextmanager`: a generator for `with`, whose block runs at its `yield`.
    pub is_manager: bool,
    /// `@asynccontextmanager`
    pub is_async_manager: bool,
    /// `async def`
    pub is_async: bool,
    /// A generator that uses what somebody sends it, or that returns a value.
    pub talks: bool,
    /// It has one branch for each type of a value, see `split.rs`.
    pub is_split: bool,
}

/// What a method belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum MethodKind {
    #[default]
    Object,
    /// It is called without parentheses.
    Property,
    Class,
    /// It only has its name from the class.
    Static,
}

/// What objects can stand for, such as the members of an enum.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Like {
    /// `Enum`
    #[default]
    Nothing,
    /// `IntEnum`, or `int` before `Enum`. Only the first one also looks like its value.
    Int { is_plain: bool },
    /// `StrEnum`, or `str` before `Enum`
    Text { is_plain: bool },
    /// `float` before `Enum`
    Float,
    /// `NamedTuple`
    Tuple,
    /// `TypedDict`. There are no objects of such a class, only dictionaries. Those of its
    /// attributes that can be left out are [`Given::Never`].
    Dict,
}

impl Like {
    /// Whether an enum has a built-in type before `Enum`.
    pub fn is_mixed(self) -> bool {
        matches!(self, Like::Int { is_plain: false } | Like::Text { is_plain: false } | Like::Float)
    }

    /// Whether its members look like their values, as in an `IntEnum`.
    pub fn is_plain(self) -> bool {
        matches!(self, Like::Int { is_plain: true } | Like::Text { is_plain: true })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Class {
    pub name: Name,
    /// Where it is, as a position in [`Tree::modules`].
    pub file: u32,
    pub base: Option<Name>,
    /// The types in the brackets after its base.
    pub base_types: Option<ExprId>,
    /// If it has type parameters, its place in [`Tree::generics`].
    pub generic: Option<u32>,
    /// If `@dataclass` stands above it, with which options.
    pub data: Option<Data>,
    /// If it is an enum, how many different objects it has. Its attribute is the number of one.
    pub members: u32,
    /// It is a `Flag`, whose attribute is the value of an object. There are other objects than its
    /// members.
    pub is_flag: bool,
    /// It is an enum without members, which others can have as their base.
    pub is_open: bool,
    pub like: Like,
    /// Their names in [`Tree::members`], of which several can stand for the same object.
    pub names: List,
    /// The attributes that are declared in its body, as a list in [`Tree::params`].
    pub fields: List,
    /// What all of its objects share, as a list in [`Tree::shared`].
    pub shared: List,
    pub is_final: bool,
    /// Its first method, and the function after its last one.
    pub methods: (u32, u32),
    /// Its first expression, and the first one after it.
    pub start: u32,
    pub end: u32,
    /// If it stands for another class below some bases, that one, see [`crate::bases`].
    pub copy_of: Option<u32>,
    pub kind: ClassKind,
    pub protocol: Protocol,
}

/// Something in the parentheses after the name of a class.
#[derive(Clone, Copy, Debug)]
pub enum Base {
    /// A class, with the types in the brackets after it.
    Class(Name, Option<ExprId>),
    /// `ABC`, `Generic`, `Protocol` and `object`, which add nothing to a class.
    Abc,
    Generic,
    Protocol,
    Object,
}

/// A class inside of another one.
#[derive(Clone, Copy, Debug)]
pub struct Nested {
    /// What the class around it is called in the tree.
    pub around: Sym,
    /// Its name in the text, and the one in the tree.
    pub name: Sym,
    pub class: Name,
    /// From its first decorator to what comes after it.
    pub start: u32,
    pub end: u32,
}

/// A class whose attributes have no types, because a call of `namedtuple` made it.
#[derive(Clone, Debug)]
pub struct Untyped {
    pub class: u32,
    /// The whole `Move = namedtuple("Move", "i j")`, or only the call in the header of a class.
    pub call: Span,
    /// The body of that class.
    pub body: Option<Body>,
}

/// Where everything in the body of a class is that `typhon check --fix` has to know.
#[derive(Clone, Default, Debug)]
pub struct Body {
    /// The text that describes the class.
    pub doc: Option<Span>,
    pub first: Span,
    /// Every `pass` and `__slots__ = ()`, which a class with a line for each part has no use for.
    pub idle: Vec<Span>,
    /// Whether something else is there.
    pub has_more: bool,
}

/// Whether a class only says what others have to have.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Protocol {
    #[default]
    No,
    /// It has `Protocol` as a base.
    Plain,
    /// The same with `@runtime_checkable`, so that `isinstance` can ask for it.
    Checkable,
}

/// Who wrote a class.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum ClassKind {
    #[default]
    Written,
    /// Its objects stand for a function. Its attributes are what that takes along: first
    /// [`Inner::taken`], and then the defaults.
    Function,
    /// Its objects have the value of one variable.
    Cell,
    /// It has no objects of its own, but is a base of several classes, as `Circle | Square` is.
    Union,
}

/// The options of a data class.
#[derive(Clone, Copy, Debug)]
pub struct Data {
    pub frozen: bool,
    pub order: bool,
    pub eq: bool,
    pub slots: bool,
}

impl Default for Data {
    fn default() -> Data {
        Data { frozen: false, order: false, eq: true, slots: false }
    }
}

/// Something that is computed once and then stays around: `name = value` in the body of a
/// class, or the default of a parameter or an attribute.
#[derive(Clone, Copy, Debug)]
pub struct Shared {
    pub is_default: bool,
    pub name: Name,
    /// The variable of the module that has the value.
    pub target: Name,
    pub ty: Option<ExprId>,
    /// [`ExprId::PLACEHOLDER`] for `name: ClassVar[...]`, which something sets later.
    pub value: ExprId,
    /// It is written as a tuple, but the list is one until somebody can tell the difference.
    pub is_tuple: bool,
    /// The first expression of the value.
    pub from: u32,
}

/// How much of a tree is the library, which comes before the code of the user. The first part of
/// it are always the exceptions.
#[derive(Clone, Copy, Default, Debug)]
pub struct Prelude {
    pub stmts: u32,
    pub functions: u32,
    pub classes: u32,
    /// Whether they start with the exceptions that Python has built in.
    pub has_exceptions: bool,
}

/// Where the lines of a file start.
#[derive(Debug)]
pub struct Lines {
    pub path: String,
    /// What Python has as its `__name__`.
    pub module: String,
    pub starts: Vec<u32>,
}

pub struct Tree<'a> {
    pub symbols: Symbols<'a>,
    pub prelude: Prelude,
    /// The first entry is a placeholder.
    pub exprs: Vec<Expr>,
    pub expr_spans: Vec<Span>,
    pub stmts: Vec<Stmt>,
    pub stmt_spans: Vec<Span>,
    /// For each name that a statement sets, where and to what if there is only one. It is worked out
    /// when somebody asks for the first of them, and whoever changes statements after that takes it
    /// away.
    pub set_once: OnceLock<HashMap<Sym, Option<(Name, ExprId)>>>,
    pub functions: Vec<Function>,
    pub classes: Vec<Class>,
    pub shared: Vec<Shared>,
    /// The methods of built-in types that are functions of the library.
    pub methods: Vec<(Builtin, Sym)>,
    /// Where `WeakMethod` needs a method.
    pub weak_methods: Vec<ExprId>,
    /// Whether the program mentions `weakref.proxy`.
    pub has_proxies: bool,
    /// `__rmul__ = __mul__` in a class: the class, the new name of the method and its own one.
    pub same_methods: Vec<(u32, Name, Sym)>,
    /// The methods that get or set what the `__init__` of an enum sets: the function, the class of
    /// the object that has the attribute, and its name.
    pub set_by_init: Vec<(u32, u32, Sym)>,
    /// Calls that Python makes itself, and what a traceback shows for them.
    pub shown: Vec<(ExprId, Span)>,
    /// The name of each enum, and of the functions that find a member by its value and by its name.
    pub finders: Vec<(Sym, Sym, Sym)>,
    /// The name of each enum, of the function that lists its members, and for a `Flag` of the one
    /// that says whether something is in it.
    pub member_lists: Vec<(Sym, Sym, Sym)>,
    /// The methods that call what a decorator made. The one that the code has is a function with
    /// the same name in the same place.
    pub forwarding: Vec<Name>,
    /// Where the code says `Self`, in order.
    pub own: Vec<u32>,
    pub untyped: Vec<Untyped>,
    /// Names that were imported and only mean something in certain places, such as `Enum`.
    pub only_there: Vec<Sym>,
    /// The attributes that are written as `object.__dict__["name"]`.
    pub own_attributes: HashSet<ExprId>,
    /// The texts at the start of classes and functions.
    pub docs: Vec<(Name, u32)>,
    /// The calls of `dataclasses.replace`, which takes fewer objects than `copy.replace`.
    pub only_data: HashSet<ExprId>,
    /// A field that `fields` returns and whose type is no text, if there is one.
    pub typed_field: Option<Name>,
    /// The calls of `__set_name__` after the classes whose values can have one.
    pub set_names: Vec<ExprId>,
    /// The classes inside of others, in the order of the text of each file.
    pub nested: Vec<Nested>,
    /// The lines of each file, if the code has an [`Expr::Place`].
    pub lines: Vec<Lines>,
    /// Each `MISSING = sentinel("MISSING")`, and the class that only this object has.
    pub sentinels: Vec<(Sym, Sym)>,
    /// Whether a type like `Literal["r", "w"]` says which values something can have.
    pub has_literals: bool,
    /// Whether the value of one part can tell what an object is: there is a `Literal[...]`, or a
    /// `TypedDict`.
    pub has_kinds: bool,
    /// Whether a function can say what its argument is, with `TypeIs[...]` or `TypeGuard[...]`.
    pub has_guards: bool,
    /// Whether a generator expression or something like it is a function here.
    pub has_kept: bool,
    /// Names that nobody can write, for what the sides of a `|` in a pattern set. Each side can
    /// give one a type of its own.
    pub either: Vec<Sym>,
    /// Variables with the name of one before them that has a type. It would count for them too.
    pub after_type: Vec<Sym>,
    /// Variables that are a single one in Python, each with the first of them. In order.
    pub split: Vec<(Sym, Sym)>,
    /// For the name of a property that code can set, the name of the methods that do that.
    pub setters: Vec<(Sym, Sym)>,
    /// The same for the methods that delete one.
    pub deleters: Vec<(Sym, Sym)>,
    /// For the name of a `@cached_property`, the attribute that keeps the value, and the one that
    /// says whether an object lacks that.
    pub kept: Vec<(Sym, Sym, Sym)>,
    /// The names of methods and attributes that only look like others, such as those of setters.
    pub apart: Vec<Sym>,
    /// The names of the members of all enums, and the numbers of their objects.
    pub members: Vec<(Name, u32)>,
    pub taken: Vec<Taken>,
    /// The name of each file, as other files import it.
    pub modules: Vec<&'a str>,
    /// Where each file of the program was imported first. Empty if there is only one.
    pub imported: Vec<Span>,
    /// The further bases of classes that have more than one, with the number of the class and the
    /// types in the brackets after them.
    pub more_bases: Vec<(u32, Name, Option<ExprId>)>,
    /// Whether a class with several bases needed other versions of some of them.
    pub has_copies: bool,
    /// Classes that can't have the bases that they ask for.
    pub wrong_bases: Vec<Diagnostic>,
    /// All bases as they are written, with the number of the class.
    pub bases: Vec<(u32, Base)>,
    /// The classes with `metaclass=ABCMeta`.
    pub abstract_classes: Vec<u32>,
    /// The function that runs all tests, which nobody wrote.
    pub tests: Option<u32>,
    /// The last statement of the program, if that runs even after an exception.
    pub at_exit: Option<StmtId>,
    /// What calls the functions for signals, if the program has any.
    pub watcher: Option<Sym>,
    pub params: Vec<Param>,
    pub args: Vec<Arg>,
    pub items: Vec<ExprId>,
    pub links: Vec<(CompareOp, ExprId)>,
    /// In the order of where they start. Outer ones come before inner ones.
    pub guards: Vec<Guard>,
    /// Every [`Expr::SetName`] and [`Expr::Take`], in the order of the expressions.
    pub named: Vec<ExprId>,
    /// Everything with type parameters, and the types in each call like `Stack[int]()`.
    pub generics: Vec<Generic>,
    /// What each `TypeVar` says.
    pub type_vars: Vec<TypeParam>,
    pub given_types: Vec<(ExprId, ExprId)>,
    /// The names of types that contain themselves, and what each stands for.
    pub recursive: Vec<(Name, ExprId)>,
    pub texts: Vec<Cow<'a, str>>,
}

impl Index<ExprId> for Tree<'_> {
    type Output = Expr;
    #[inline]
    fn index(&self, id: ExprId) -> &Expr {
        &self.exprs[id.index()]
    }
}

impl Index<StmtId> for Tree<'_> {
    type Output = Stmt;
    #[inline]
    fn index(&self, id: StmtId) -> &Stmt {
        &self.stmts[id.0 as usize]
    }
}

impl<'a> Tree<'a> {
    pub fn name(&self, name: Name) -> &'a str {
        self.symbols.name(name.sym)
    }

    fn nested_at(&self, class: Name) -> Option<&Nested> {
        self.nested.iter().find(|nested| nested.class.at == class.at)
    }

    /// The name of a class with those around it, as in `Tree.Node`.
    pub fn name_of_class(&self, class: Name) -> Cow<'a, str> {
        if let Some(sentinel) = self.sentinels.iter().find(|sentinel| sentinel.1 == class.sym) {
            return self.symbols.name(sentinel.0).into();
        }
        let Some(nested) = self.nested_at(class) else { return self.name(class).into() };
        let around = self.nested.iter().find(|other| other.class.sym == nested.around);
        let around = around.map_or(self.symbols.name(nested.around).into(), |around| self.name_of_class(around.class));
        format!("{around}.{}", self.name(class)).into()
    }

    /// What Python calls an attribute that is written with this name: a private one has the name
    /// of its class in it.
    pub fn full_name(&self, name: Name) -> Cow<'a, str> {
        if !self.name(name).starts_with("__") {
            return self.name(name).into();
        }
        let is_over = |class: &Class| self.nested_at(class.name).is_some_and(|nested| nested.end <= name.at);
        let around = self.classes.iter().filter(|class| class.kind == ClassKind::Written && class.name.at <= name.at);
        around
            .filter(|class| !is_over(class))
            .map(|class| class.name)
            .max_by_key(|class| class.at)
            .map_or(self.name(name).into(), |class| self.full_name_in(class, name.sym))
    }

    /// The same for one that is written in this class.
    pub fn full_name_in(&self, class: Name, name: Sym) -> Cow<'a, str> {
        match (self.symbols.name(name), self.name(class).trim_start_matches('_')) {
            (text, "") => text.into(),
            (text, class) if text.starts_with("__") && !text.ends_with("__") => format!("_{class}{text}").into(),
            (text, _) => text.into(),
        }
    }

    pub fn span(&self, id: ExprId) -> Span {
        self.expr_spans[id.index()]
    }

    pub fn stmt_span(&self, id: StmtId) -> Span {
        self.stmt_spans[id.0 as usize]
    }

    /// What a statement with `yield from` gives all items of. It is a loop around a `yield`, and
    /// both start at the same place.
    pub fn yields_from(&self, id: StmtId) -> Option<ExprId> {
        let StmtKind::For { target, items, .. } = self[id].kind else { return None };
        let inner = StmtId(id.0 + 1);
        let is_it = matches!(self[inner].kind, StmtKind::Yield(_)) && self.stmt_span(inner).lo == target.at;
        (is_it && target.at == self.stmt_span(id).lo).then_some(items)
    }

    /// The method of a class of the library that `copy.copy` calls.
    pub fn copy_method(&self, class: u32) -> Option<u32> {
        let class = &self.classes[class as usize];
        let mut methods = (class.methods.0..class.methods.1).filter(|_| Source::is_library(class.file as usize));
        methods.find(|&method| matches!(self.name(self.functions[method as usize].name), "copy" | "_copy"))
    }

    /// Whether a class of the library is only there as the base of others.
    pub fn is_only_base(&self, class: u32) -> bool {
        let class = &self.classes[class as usize];
        Source::is_only_base(class.file as usize, self.name(class.name))
    }

    /// Whether something is written in the body of a function.
    pub fn is_in_body(&self, f: &Function, span: Span) -> bool {
        let last = &self.stmt_spans[f.body.0.0 as usize..f.body.1.0 as usize];
        f.header.hi <= span.lo && last.last().is_some_and(|last| span.hi <= last.hi)
    }

    pub fn name_span(&self, name: Name) -> Span {
        Span::new(name.at, name.at + self.name(name).len() as u32)
    }

    /// The `try` with the block of a `with`, by the statement that keeps its manager.
    pub fn block_of(&self, manager: StmtId) -> StmtId {
        let mut at = self[manager].end;
        while !matches!(self[at].kind, StmtKind::Try { .. }) {
            at = self[at].end;
        }
        at
    }

    /// The text of `RefuseLater(False, "...")`, if a function starts with that.
    pub fn refusal(&self, first: StmtId) -> Option<&str> {
        let StmtKind::Expr(value) = self.stmts.get(first.0 as usize)?.kind else { return None };
        let Expr::Call { callee, args } = self[value] else { return None };
        let [Arg { value: allowed, .. }, Arg { value: text, .. }] = self.args[args.range()] else { return None };
        match (self[allowed], self[text]) {
            (Expr::Bool(false), Expr::Str(text)) if self.symbols.name(callee) == "RefuseLater" => {
                Some(&self.texts[text as usize])
            }
            _ => None,
        }
    }

    /// Whether the last argument of a call passes on what a function with `*args: P.args` got.
    pub fn passes_all(&self, args: &[Arg]) -> bool {
        let Some(Expr::Spread(items)) = args.last().map(|arg| self[arg.value]) else { return false };
        let Expr::Name(name) = self[items] else { return false };
        self.params.iter().any(|param| param.given == Given::All && param.name.sym == name)
    }

    pub fn params(&self, function: &Function) -> &[Param] {
        &self.params[function.params.range()]
    }

    /// Every `:=` in this stretch of expressions, except for what was left out since then.
    pub fn named_in(&self, from: usize, end: usize) -> impl Iterator<Item = ExprId> + Clone {
        let place = |at: usize| self.named.partition_point(|id| id.index() < at);
        let all = if self.named.is_empty() { &[] } else { &self.named[place(from)..place(end)] };
        all.iter().copied().filter(|&id| matches!(self[id], Expr::SetName { .. } | Expr::Take { .. }))
    }

    /// Whether there is one.
    pub fn has_named_in(&self, from: usize, end: usize) -> bool {
        self.named_in(from, end).next().is_some()
    }

    /// The variable that one of [`Tree::named`] sets, and to what.
    pub fn named_by(&self, id: ExprId) -> (Name, ExprId) {
        match self[id] {
            Expr::SetName { target, value } | Expr::Take { target, value } => (target, value),
            _ => unreachable!("only these are there"),
        }
    }

    /// Whether `None` is one of the types that a type stands for. Nobody knows that if one of
    /// the names in `open` is among them, because that isn't done yet.
    pub fn is_none_one_of(&self, ty: ExprId, open: &mut Vec<Sym>) -> Option<bool> {
        match self[ty] {
            Expr::NoneValue => Some(true),
            Expr::Binary(BinaryOp::Or, left, right) => {
                let (left, right) = (self.is_none_one_of(left, open)?, self.is_none_one_of(right, open)?);
                Some(left || right)
            }
            Expr::Name(sym) if open.contains(&sym) => None,
            Expr::Name(sym) if let Some(known) = self.recursive.iter().find(|known| known.0.sym == sym) => {
                open.push(sym);
                let found = self.is_none_one_of(known.1, open);
                open.pop();
                found
            }
            _ => Some(false),
        }
    }

    /// The first of the expressions that a whole one is made of, if it can have a `:=` in it.
    pub fn first_of(&self, id: ExprId) -> usize {
        let items = |list: List| self.items[list.range()].first().copied();
        let args = |list: List| self.args[list.range()].first().map(|arg| arg.value);
        let mut at = id;
        loop {
            let first = match self[at] {
                Expr::Unary(_, a) | Expr::Binary(_, a, _) | Expr::Compare(_, a, _) | Expr::Spread(a) => Some(a),
                Expr::Join(list) | Expr::And(list) | Expr::Or(list) | Expr::List(list) => items(list),
                Expr::Fill { items: list, .. } => items(list),
                Expr::Dict(list) | Expr::Set(list) | Expr::Tuple(list) | Expr::Slice(list) => items(list),
                Expr::Chain(links) => self.links[links.range()].first().map(|link| link.1),
                // One with a `:=` in its test has that first.
                Expr::IfElse { test, then, .. } => Some(test.min(then)),
                Expr::Call { args: list, .. } | Expr::Method { args: list, .. } | Expr::Apply(list) => args(list),
                Expr::Attribute { object, .. } | Expr::Item { object, .. } => Some(object),
                Expr::Show { value, .. } | Expr::Bind { value, .. } | Expr::SetName { value, .. } => Some(value),
                Expr::Take { value, .. } | Expr::Fits { value, .. } | Expr::Pause { value, .. } => Some(value),
                Expr::Each { items, .. } => Some(items),
                Expr::Comprehension { each, .. } => Some(each),
                _ => None,
            };
            // What is empty has no parts, and those of a closure come right before it.
            match first.filter(|first| first.index() < at.index()) {
                Some(first) => at = first,
                None => return at.index(),
            }
        }
    }

    /// Where the parts of an expression are, with that itself.
    pub fn parts_of(&self, whole: ExprId) -> Range<usize> {
        self.first_of(whole)..whole.index() + 1
    }

    /// Whether an expression is a part of another one, or that itself.
    pub fn is_part(&self, id: ExprId, whole: ExprId) -> bool {
        self.parts_of(whole).contains(&id.index())
    }

    /// The statements of a block, without the ones nested inside them.
    pub fn block(&self, first: StmtId, end: StmtId) -> impl Iterator<Item = StmtId> {
        let mut at = first;
        std::iter::from_fn(move || {
            let here = at;
            (here < end).then(|| {
                at = self[here].end;
                here
            })
        })
    }

    /// The places that a slice takes from something with this many parts, if its bounds are
    /// written out.
    pub fn slice_of(&self, index: ExprId, count: usize) -> Option<Vec<usize>> {
        let Expr::Slice(bounds) = self[index] else { return None };
        let bound = |index: usize| match self.items[bounds.range()][index] {
            id if matches!(self[id], Expr::NoneValue) => Some(None),
            id => self.literal_int(id).map(Some),
        };
        let (step, count) = (bound(2)?.unwrap_or(1), count as i64);
        let (low, high) = if step < 0 { (-1, count - 1) } else { (0, count) };
        let place = |at: Option<i64>, otherwise: i64| {
            at.map_or(otherwise, |at| if at < 0 { at + count } else { at }.clamp(low, high))
        };
        let (start, stop) = if step < 0 { (high, low) } else { (low, high) };
        let (mut at, stop, mut all) = (place(bound(0)?, start), place(bound(1)?, stop), vec![]);
        while step != 0 && if step < 0 { at > stop } else { at < stop } {
            all.push(at as usize);
            at += step;
        }
        (step != 0).then_some(all)
    }

    /// The type next to `| None`, or the type itself.
    pub fn unless_none(&self, ty: ExprId) -> ExprId {
        match self[ty] {
            Expr::Binary(BinaryOp::Or, some, none) if matches!(self[none], Expr::NoneValue) => some,
            Expr::Binary(BinaryOp::Or, none, some) if matches!(self[none], Expr::NoneValue) => some,
            _ => ty,
        }
    }

    /// Whether what stands in the brackets of `Literal[...]` says that a parameter is always `None`.
    /// Only the library and functions with `@overload` have that.
    pub fn is_nothing(&self, index: ExprId) -> bool {
        match self[index] {
            Expr::Tuple(both) => matches!(self[self.items[both.start as usize]], Expr::NoneValue),
            kind => matches!(kind, Expr::NoneValue),
        }
    }

    /// The value of a condition that is written as a constant, like `while True`.
    pub fn literal_truth(&self, id: ExprId) -> Option<bool> {
        match self[id] {
            Expr::Bool(value) => Some(value),
            Expr::Int(value) => Some(value != 0),
            _ => None,
        }
    }

    /// Whether the attributes of a class have fixed places in Python, too.
    pub fn has_slots(&self, class: u32) -> bool {
        let code = &self.classes[class as usize];
        let mut shared = self.shared[code.shared.range()].iter();
        code.data.is_some_and(|data| data.slots) || shared.any(|one| self.name(one.name) == "__slots__")
    }

    /// The name of the methods that `object.name = value` calls, if a class has a property with
    /// this name that can be set.
    pub fn setter(&self, name: Sym) -> Option<Sym> {
        self.setters.iter().find(|setter| setter.0 == name).map(|setter| setter.1)
    }

    /// The name of the methods that `del object.name` calls.
    pub fn deleter(&self, name: Sym) -> Option<Sym> {
        self.deleters.iter().find(|deleter| deleter.0 == name).map(|deleter| deleter.1)
    }

    /// Whether a name belongs to a call of `namedtuple`, or to what that made.
    pub fn is_untyped(&self, name: Name) -> bool {
        let is_of = |of: &Untyped| {
            of.call.lo <= name.at && name.at < of.call.hi || self.classes[of.class as usize].name.at == name.at
        };
        self.untyped.iter().any(is_of)
    }

    /// Notes that the code says `Self` here. The files are read in any order.
    pub(crate) fn note_own(&mut self, at: u32) {
        self.own.insert(self.own.partition_point(|&own| own < at), at);
    }

    /// Whether a type is `Self` or `Self | None`.
    pub fn is_own(&self, ty: ExprId) -> bool {
        match self[ty] {
            Expr::Name(_) => self.own.binary_search(&self.span(ty).lo).is_ok(),
            Expr::Binary(BinaryOp::Or, ty, none) => matches!(self[none], Expr::NoneValue) && self.is_own(ty),
            _ => false,
        }
    }

    /// A whole number written out, with its sign, if it fits in 64 bits.
    pub fn literal_int(&self, id: ExprId) -> Option<i64> {
        match self[id] {
            Expr::Int(value) => i64::try_from(value).ok(),
            Expr::Unary(UnaryOp::Neg, inner) => match self[inner] {
                Expr::Int(value) => 0i64.checked_sub_unsigned(value),
                _ => None,
            },
            _ => None,
        }
    }
}

// The sizes are part of the design.
const _: () = assert!(size_of::<Expr>() == 16 && size_of::<Option<ExprId>>() == 4 && size_of::<Stmt>() <= 24);

impl Tree<'_> {
    /// The file with this byte, and the number of the line.
    pub fn line_of(&self, byte: u32) -> (&Lines, usize) {
        let file = self.lines.partition_point(|file| file.starts[0] <= byte).saturating_sub(1);
        let lines = &self.lines[file];
        (lines, lines.starts.partition_point(|&start| start <= byte).max(1))
    }
}
