//! Functions that nobody wrote. `len`, `Point` and `items.append` can be called, and in the
//! place of a value they become `lambda x: len(x)`, `lambda x, y: Point(x, y)` and, with
//! `items` taken along, `lambda x: items.append(x)`. So everything after the parser only knows
//! one kind of function.

use crate::parser::{NO_CLASS, NO_FUNCTION};
use crate::*;
use typhon_base::Span;

/// What stands left of the dot, if there is one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Left {
    Nothing,
    /// A value, which the function takes along.
    Object,
    /// A module, or the class of a method that doesn't need an object.
    Owner,
    /// A built-in type, whose method gets its object as the first argument.
    Type,
    /// The same for a class. An object of a class below can have another method of that name.
    Class,
}

impl Tree<'_> {
    /// Puts a function with these parameters in the place of an expression that can be called
    /// like that. `outer` is the function around it. Returns the class of the new one.
    pub fn wrap(&mut self, id: ExprId, left: Left, own_params: &[Param], outer: Option<u32>) -> u32 {
        let (whole, span) = (self[id], self.span(id));
        let (name, object) = match whole {
            Expr::Attribute { object, name } => (name, Some(object)),
            Expr::Name(name) => (name, None),
            _ => unreachable!("nothing else can be called without being a value"),
        };
        let text = self.symbols.name(name);
        let name_of = |sym: Sym| Name { sym, at: span.lo };
        let plain = |sym: Sym| Param { name: name_of(sym), ty: None, default: None, given: Given::ByPlace };
        let (function, mut params) = (self.functions.len() as u32, vec![plain(self.symbols.fresh(text))]);
        params.extend(own_params);
        let own = object.filter(|_| left == Left::Object).map(|object| {
            let field = self.symbols.fresh("object");
            let default = Some(self.add_made(Expr::Name(field), span));
            // Nobody can give it, because nobody knows its name.
            let name = name_of(self.symbols.fresh("object"));
            params.push(Param { name, ty: None, default, given: Given::ByName });
            (object, name.sym, plain(field))
        });
        let start = self.exprs.len() as u32;
        let first = match (own, object) {
            (Some((_, sym, _)), _) => Some(Expr::Name(sym)),
            (None, object) => object.filter(|_| matches!(left, Left::Owner | Left::Class)).map(|owner| self[owner]),
        };
        let mut args: Vec<Arg> = vec![];
        if let Some(first) = first {
            args.push(Arg { name: None, value: self.add_made(first, span) });
        }
        for param in own_params {
            let mut value = self.add_made(Expr::Name(param.name.sym), span);
            if param.given == Given::Rest {
                value = self.add_made(Expr::Spread(value), span);
            }
            let name = match param.given {
                Given::ByName | Given::Here => Some(param.name),
                Given::Others => Some(name_of(Sym::OTHERS)),
                _ => None,
            };
            args.push(Arg { name, value });
        }
        let args = keep(&mut self.args, &args);
        // `Color` finds the member with a value.
        let callee = self.finders.iter().find(|of| of.0 == name).map_or(name, |of| of.1);
        let call = if object.is_some() { Expr::Method { name, args } } else { Expr::Call { callee, args } };
        let value = self.add_made(call, span);
        let body = StmtId(self.stmts.len() as u32 + 1);
        let end = StmtId(body.0 + 1);
        self.stmts.extend([StmtKind::Def(function), StmtKind::Return(Some(value))].map(|kind| Stmt { kind, end }));
        self.stmt_spans.extend([span; 2]);
        let fields: Vec<Param> = own.iter().map(|own| own.2).collect();
        let class = self.classes.len() as u32;
        self.classes.push(Class {
            name: name_of(self.symbols.fresh(text)),
            fields: keep(&mut self.params, &fields),
            methods: (function, function + 1),
            kind: ClassKind::Function,
            ..NO_CLASS
        });
        self.functions.push(Function {
            name: params[0].name,
            params: keep(&mut self.params, &params),
            header: span,
            body: (body, end),
            exprs: (start, self.exprs.len() as u32),
            class: Some(class),
            object: Some(class),
            remarks: Remarks { is_hidden: true, ..Remarks::default() },
            inner: Some(Inner { outer, taken: List::default(), is_lambda: true, is_alone: true }),
            ..NO_FUNCTION
        });
        let taken: Vec<ExprId> = own.iter().flat_map(|own| [ExprId::PLACEHOLDER, own.0]).collect();
        self.exprs[id.index()] = Expr::Closure { function, defaults: keep(&mut self.items, &taken) };
        class
    }

    /// Adds a class that stands for several others. Returns its number.
    pub fn stand_for(&mut self, classes: &[u16]) -> u16 {
        let first = self.classes[classes[0] as usize].name;
        // `isinstance(x, Box)` can mean every kind of `Box`, so it needs a name for all of them.
        let name = Name { sym: self.symbols.fresh(self.symbols.name(first.sym)), at: first.at };
        self.classes.push(Class { name, kind: ClassKind::Union, ..NO_CLASS });
        self.classes.len() as u16 - 1
    }

    /// Parameters for something that isn't written in Python.
    pub fn plain_params(&mut self, id: ExprId, count: usize) -> Vec<Param> {
        let at = self.span(id).lo;
        let name = |sym: Sym| Name { sym, at };
        let param = |name: Name| Param { name, ty: None, default: None, given: Given::ByPlace };
        (0..count).map(|_| param(name(self.symbols.fresh("argument")))).collect()
    }

    /// Adds an expression that nobody wrote.
    pub fn add_made(&mut self, expr: Expr, span: Span) -> ExprId {
        self.exprs.push(expr);
        self.expr_spans.push(span);
        ExprId::new(self.exprs.len() - 1)
    }

    /// Gives a function a new body that only returns what `make` adds.
    pub fn returns_instead(&mut self, function: u32, make: impl FnOnce(&mut Self) -> ExprId) {
        let start = self.exprs.len() as u32;
        let value = make(self);
        let code = &mut self.functions[function as usize];
        code.exprs = (start, self.exprs.len() as u32);
        self.stmts[code.body.0.0 as usize].kind = StmtKind::Return(Some(value));
    }

    /// Adds a copy of a property of the library that has another name, which its `"?"` becomes.
    pub fn property_for(&mut self, generic: u32, name: Sym) -> u32 {
        let Item::Function(function) = self.copy(generic) else { unreachable!("it is a method") };
        self.functions[function as usize].name.sym = name;
        let text = self.keep_text(self.symbols.name(name).into());
        let (start, end) = self.functions[function as usize].exprs;
        for id in start..end {
            if let Expr::Str(old) = self.exprs[id as usize]
                && self.texts[old as usize] == "?"
            {
                self.exprs[id as usize] = Expr::Str(text);
            }
        }
        function
    }

    /// Lets a copy of a method of the library set the property with this name.
    pub fn setter_for(&mut self, generic: u32, property: Sym) -> u32 {
        let function = self.property_for(generic, property);
        let name = self.setter(property).unwrap_or_else(|| {
            let own = self.symbols.fresh(self.symbols.name(property));
            self.setters.push((property, own));
            self.apart.push(own);
            own
        });
        self.functions[function as usize].name.sym = name;
        function
    }

    pub fn keep_args(&mut self, values: &[ExprId]) -> List {
        let args: Vec<Arg> = values.iter().map(|&value| Arg { name: None, value }).collect();
        keep(&mut self.args, &args)
    }

    pub fn keep_items(&mut self, values: &[ExprId]) -> List {
        keep(&mut self.items, values)
    }

    pub fn keep_text(&mut self, text: String) -> u32 {
        self.texts.push(text.into());
        self.texts.len() as u32 - 1
    }
}

fn keep<T: Clone>(all: &mut Vec<T>, more: &[T]) -> List {
    all.extend_from_slice(more);
    List { start: (all.len() - more.len()) as u32, len: more.len() as u32 }
}
