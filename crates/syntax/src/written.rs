//! Functions that the compiler writes. Where a program looks something up by its name, such as with
//! `getattr`, one of these compares that with all names that there are. So everything after the
//! checker only sees ordinary code.

use crate::parser::NO_FUNCTION;
use crate::*;
use typhon_base::Span;

/// An expression of such a function.
#[derive(Clone, PartialEq, Debug)]
pub enum Say {
    /// One of its parameters, by its place.
    Param(usize),
    Name(Sym),
    Text(String),
    Bool(bool),
    None,
    Attribute(Box<Say>, Sym),
    Not(Box<Say>),
    /// `text == name`
    Equal(Box<Say>, Box<Say>),
    /// `a is b`
    Same(Box<Say>, Box<Say>),
    Call(Sym, Vec<Say>),
    /// An argument with a name, for such a call.
    Named(Sym, Box<Say>),
    Method(Box<Say>, &'static str, Vec<Say>),
    List(Vec<Say>),
}

/// A statement of such a function.
#[derive(Clone, PartialEq, Debug)]
pub enum Do {
    If(Say, Vec<Do>),
    /// `try` with a single `except` for a class of exceptions
    Try(Vec<Do>, Sym, Vec<Do>),
    Return(Say),
    /// `object.name = value`
    Put(Say, Sym, Say),
    /// `object[key] = value`
    PutItem(Say, Say, Say),
    /// `del object.name`
    Delete(Say, Sym),
    Say(Say),
    /// One statement after the other
    Both(Box<Do>, Box<Do>),
}

impl Say {
    pub fn attribute(self, name: Sym) -> Say {
        Say::Attribute(Box::new(self), name)
    }

    pub fn equals(self, text: &str) -> Say {
        Say::Equal(Box::new(self), Box::new(Say::Text(text.into())))
    }

    pub fn method(self, name: &'static str, args: Vec<Say>) -> Say {
        Say::Method(Box::new(self), name, args)
    }

    pub fn is(self, other: Say) -> Say {
        Say::Same(Box::new(self), Box::new(other))
    }

    pub fn is_a(self, class: Sym) -> Say {
        Say::Call(Sym::of(Builtin::IsInstance), vec![self, Say::Name(class)])
    }
}

struct Writer<'w, 't> {
    tree: &'w mut Tree<'t>,
    params: Vec<Name>,
    span: Span,
}

impl Writer<'_, '_> {
    fn say(&mut self, what: &Say) -> ExprId {
        let expr = match what {
            &Say::Param(place) => Expr::Name(self.params[place].sym),
            &Say::Name(name) => Expr::Name(name),
            Say::Text(text) => Expr::Str(self.tree.keep_text(text.clone())),
            &Say::Bool(value) => Expr::Bool(value),
            Say::None => Expr::NoneValue,
            Say::Attribute(object, name) => Expr::Attribute { object: self.say(object), name: *name },
            Say::Named(_, value) => return self.say(value),
            Say::Not(value) => Expr::Unary(UnaryOp::Not, self.say(value)),
            Say::Equal(left, right) => {
                let left = self.say(left);
                Expr::Compare(CompareOp::Eq, left, self.say(right))
            }
            Say::Same(left, right) => {
                let left = self.say(left);
                Expr::Compare(CompareOp::Is, left, self.say(right))
            }
            Say::Call(callee, args) => {
                let values: Vec<ExprId> = args.iter().map(|arg| self.say(arg)).collect();
                let kept = self.tree.keep_args(&values);
                for (at, arg) in kept.range().zip(args) {
                    if let &Say::Named(sym, _) = arg {
                        self.tree.args[at].name = Some(Name { sym, at: self.span.lo });
                    }
                }
                Expr::Call { callee: *callee, args: kept }
            }
            Say::List(items) => {
                let items: Vec<ExprId> = items.iter().map(|item| self.say(item)).collect();
                Expr::List(self.tree.keep_items(&items))
            }
            Say::Method(object, name, args) => {
                let mut all = vec![self.say(object)];
                all.extend(args.iter().map(|arg| self.say(arg)));
                Expr::Method { name: self.tree.symbols.known(name), args: self.tree.keep_args(&all) }
            }
        };
        self.tree.add_made(expr, self.span)
    }

    fn open(&mut self) -> usize {
        self.tree.stmts.push(Stmt { kind: StmtKind::Pass, end: StmtId(0) });
        self.tree.stmt_spans.push(self.span);
        self.tree.stmts.len() - 1
    }

    fn close(&mut self, at: usize, kind: StmtKind) {
        self.tree.stmts[at] = Stmt { kind, end: self.next() };
    }

    fn next(&self) -> StmtId {
        StmtId(self.tree.stmts.len() as u32)
    }

    fn block(&mut self, all: &[Do]) {
        if all.is_empty() {
            let at = self.open();
            self.close(at, StmtKind::Pass);
        }
        for what in all {
            if let Do::Both(first, second) = what {
                [first, second].iter().for_each(|one| self.block(std::slice::from_ref(&***one)));
                continue;
            }
            let at = self.open();
            let kind = match what {
                Do::If(test, then) => {
                    let test = self.say(test);
                    self.block(then);
                    StmtKind::If { test, other: self.next() }
                }
                Do::Try(body, class, otherwise) => {
                    self.block(body);
                    let handlers = self.next();
                    let handler = self.open();
                    let classes = Some(self.say(&Say::Name(*class)));
                    self.block(otherwise);
                    self.close(handler, StmtKind::Except { classes, name: None });
                    StmtKind::Try { handlers, other: self.next(), last: self.next() }
                }
                Do::Return(value) => StmtKind::Return(Some(self.say(value))),
                Do::Put(object, name, value) => {
                    let object = self.say(object);
                    let place = self.tree.add_made(Expr::Attribute { object, name: *name }, self.span);
                    StmtKind::Put { place, value: self.say(value) }
                }
                Do::PutItem(object, key, value) => {
                    let object = self.say(object);
                    let index = self.say(key);
                    let place = self.tree.add_made(Expr::Item { object, index }, self.span);
                    StmtKind::Put { place, value: self.say(value) }
                }
                Do::Delete(object, name) => {
                    let object = self.say(object);
                    StmtKind::Delete(self.tree.add_made(Expr::Attribute { object, name: *name }, self.span))
                }
                Do::Say(what) => StmtKind::Expr(self.say(what)),
                Do::Both(..) => unreachable!("these are two statements"),
            };
            self.close(at, kind);
        }
    }
}

impl Tree<'_> {
    /// Adds a function without a body. It is in the library where the name `at` is.
    pub fn new_function(&mut self, at: Name, params: usize) -> u32 {
        let text = self.name(at);
        let name = Name { sym: self.symbols.fresh(text), ..at };
        let param = |tree: &mut Self| {
            let name = Name { sym: tree.symbols.fresh("argument"), ..at };
            Param { name, ty: None, default: None, given: Given::ByPlace }
        };
        let start = self.params.len() as u32;
        for _ in 0..params {
            let param = param(self);
            self.params.push(param);
        }
        let end = StmtId(self.stmts.len() as u32);
        let exprs = self.exprs.len() as u32;
        self.functions.push(Function {
            name,
            params: List { start, len: params as u32 },
            header: self.name_span(at),
            body: (end, end),
            exprs: (exprs, exprs),
            remarks: Remarks { is_hidden: true, ..Remarks::default() },
            ..NO_FUNCTION
        });
        self.functions.len() as u32 - 1
    }

    /// Gives such a function another body. Returns the functions that only the old one had.
    pub fn write_function(&mut self, number: u32, body: &[Do]) -> Vec<u32> {
        let code = self.functions[number as usize];
        let inner = |expr: &Expr| if let Expr::Closure { function, .. } = *expr { Some(function) } else { None };
        let gone = self.exprs[code.exprs.0 as usize..code.exprs.1 as usize].iter().filter_map(inner).collect();
        if code.body.0 != code.body.1 {
            // The statement before the body says where the function is.
            for at in code.body.0.0 - 1..code.body.1.0 {
                self.stmts[at as usize] = Stmt { kind: StmtKind::Pass, end: StmtId(at + 1) };
            }
        }
        let params = self.params(&code).iter().map(|param| param.name).collect();
        let (start, span) = (self.exprs.len() as u32, code.header);
        let mut writer = Writer { tree: self, params, span };
        let at = writer.open();
        let first = writer.next();
        writer.block(body);
        writer.close(at, StmtKind::Def(number));
        let end = StmtId(self.stmts.len() as u32);
        let exprs = (start, self.exprs.len() as u32);
        let code = &mut self.functions[number as usize];
        (code.body, code.exprs) = ((first, end), exprs);
        gone
    }
}
