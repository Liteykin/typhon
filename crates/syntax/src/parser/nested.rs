//! What a class sees in its own body: the values above, and the classes inside of it.
//!
//! In Python, a class body is a scope of its own, which only the lines right in it can see. The
//! methods need `Tree.Node` or `self.Node`. To the rest of the compiler, a class inside of another
//! one is like any other. It has a name that nobody can write, and is read before the class around
//! it.

use super::*;

/// The names of the class around this point that its own lines can use.
#[derive(Default)]
pub(super) struct Scope {
    class: Option<Sym>,
    names: Vec<(Sym, Own)>,
    /// Where they were used.
    used: Vec<u32>,
}

#[derive(Clone, Copy)]
enum Own {
    /// A class, or the hidden variable for a value.
    Name(Sym),
    /// The same value each time.
    Value(ExprId),
}

/// `self` or `cls` in a method.
#[derive(Clone, Copy)]
pub(super) struct OwnObject {
    pub name: Sym,
    /// The name as it is written. In an imported file, `name` is only used there.
    written: Sym,
    class: Sym,
    /// How many names were hidden before the code of the method.
    hidden: usize,
}

impl<'a> Parser<'a> {
    /// Finds all classes inside of others in a file. The code above them can mention them too.
    pub(super) fn find_nested(&mut self) {
        let text = self.source.text_of(self.file);
        let is_inside = |(at, _): (usize, &str)| {
            let line = &text[text[..at].rfind('\n').map_or(0, |end| end + 1)..at];
            !line.is_empty() && line.bytes().all(|c| c == b' ' || c == b'\t')
        };
        if self.in_library || !text.match_indices("class ").any(is_inside) {
            return;
        }
        let mut lexer = Lexer::new(self.source, self.file);
        // The class that each block around the next token belongs to, if it is one.
        let mut blocks: Vec<Option<Sym>> = vec![];
        let (mut next, mut start, mut last) = (None, None, Kind::Newline);
        loop {
            let token = lexer.next(&mut self.tree.symbols);
            if last == Kind::Newline && token.kind != Kind::Indent {
                self.end_nested(next.take(), token.lo);
            }
            match token.kind {
                Kind::Indent => blocks.push(next.take()),
                Kind::Dedent => self.end_nested(blocks.pop().flatten(), token.lo),
                Kind::At if matches!(last, Kind::Newline | Kind::Indent | Kind::Dedent) => {
                    start.get_or_insert(token.lo);
                }
                Kind::Def => start = None,
                Kind::Class => {
                    let (start, name) = (start.take().unwrap_or(token.lo), lexer.next(&mut self.tree.symbols));
                    next = match blocks.last() {
                        None => Some(self.meaning_in(self.file, name.sym)),
                        Some(&Some(around)) => {
                            let own = self.tree.symbols.fresh(self.tree.symbols.name(name.sym));
                            let class = Name { sym: own, at: name.lo };
                            self.tree.nested.push(Nested { around, name: name.sym, class, start, end: u32::MAX });
                            Some(own)
                        }
                        Some(None) => None,
                    };
                }
                Kind::End => break,
                _ => {}
            }
            last = token.kind;
        }
    }

    fn end_nested(&mut self, class: Option<Sym>, end: u32) {
        if let Some(class) = class
            && let Some(nested) = self.tree.nested.iter_mut().rfind(|nested| nested.class.sym == class)
        {
            nested.end = end;
        }
    }

    /// Reads the classes inside of the one that starts here, and comes back.
    pub(super) fn read_nested(&mut self, around: Sym) -> Result<()> {
        let is_it = |nested: &Nested| nested.around == around;
        if !self.tree.nested.iter().any(is_it) {
            return Ok(());
        }
        let all: Vec<Nested> = self.tree.nested.iter().filter(|nested| is_it(nested)).copied().collect();
        let (begin, sees) = (self.again(), std::mem::replace(&mut self.sees_scope, true));
        self.scopes.push(Scope { class: Some(around), ..Scope::default() });
        for nested in all {
            // The end of the block above is at the same place.
            while self.tok.lo < nested.start || self.is(Kind::Dedent) {
                self.advance();
            }
            self.inside = Some(nested.class.sym);
            match self.is(Kind::At) {
                true => self.decorated()?,
                false => self.class(Above::default())?,
            }
            self.add_to_scope(nested.name, Own::Name(nested.class.sym));
        }
        self.scopes.pop();
        self.sees_scope = sees;
        self.go_again(&begin);
        Ok(())
    }

    /// Whether a class inside of the one that is being read starts here. It was read already.
    pub(super) fn nested_here(&self) -> Option<Nested> {
        let is_it = |nested: &&Nested| nested.start == self.tok.lo && Some(nested.around) == self.class_name;
        self.tree.nested.iter().find(is_it).copied()
    }

    /// Goes past such a class. From here on, the lines around it can use its name.
    pub(super) fn pass_nested(&mut self, nested: Nested) -> Result<()> {
        self.check_replaces(Name { sym: nested.name, at: nested.class.at }, Some(nested.class.sym))?;
        let class = self.tree.classes.iter().find(|class| class.name.sym == nested.class.sym);
        // What is inside of it runs before everything around it.
        if class.is_some_and(|class| self.computes(class.shared.range()))
            && self.computes(self.first_shared..self.tree.shared.len())
        {
            let what = "a class with values that call something, below other such values of the class around it, is";
            return unsupported(what, self.tree.name_span(nested.class));
        }
        while self.is(Kind::At) {
            while self.advance().kind != Kind::Newline {}
        }
        self.pass_block()?;
        self.add_to_scope(nested.name, Own::Name(nested.class.sym));
        Ok(())
    }

    fn computes(&self, shared: std::ops::Range<usize>) -> bool {
        let is_call = |expr: &Expr| matches!(expr, Expr::Call { .. } | Expr::Method { .. } | Expr::Apply(_));
        let values = self.tree.shared[shared].iter().filter(|shared| shared.value != ExprId::PLACEHOLDER);
        values.into_iter().any(|one| self.tree.exprs[one.from as usize..=one.value.index()].iter().any(is_call))
    }

    /// Fails if a class of the same name is in the class around this point already, or in a base.
    /// `self.Node` would mean the last one, and depend on the object.
    pub(super) fn check_replaces(&self, name: Name, class: Option<Sym>) -> Result<()> {
        let Some(around) = self.class_name.filter(|_| !self.tree.nested.is_empty()) else { return Ok(()) };
        let base = self.base_of(around).and_then(|base| self.nested_in(base, name.sym));
        let same = self.nested_in(around, name.sym).filter(|&found| Some(found) != class).or(base);
        let Some(same) = same else { return Ok(()) };
        let nested = self.tree.nested.iter().find(|nested| nested.class.sym == same).expect("it was found there");
        let text = self.tree.name(name);
        let problem = Diagnostic::unsupported(
            &format!("another meaning for `{text}`, which is a class inside of this one or its base, is"),
            Span::new(name.at, name.at + text.len() as u32),
        );
        Err(Box::new(problem.also(self.tree.name_span(nested.class), "the first one")))
    }

    /// What a class has under this name, if that is a class inside of it or of its bases.
    pub(super) fn nested_in(&self, class: Sym, name: Sym) -> Option<Sym> {
        let nested = &self.tree.nested;
        let of_class = |class: Sym| nested.iter().find(|nested| nested.around == class && nested.name == name);
        let mut around = if nested.is_empty() { None } else { Some(class) };
        for _ in 0..=self.tree.classes.len() {
            let class = around?;
            if let Some(found) = of_class(class) {
                return Some(found.class.sym);
            }
            around = self.base_of(class);
        }
        None
    }

    fn base_of(&self, class: Sym) -> Option<Sym> {
        let base = match self.class_name == Some(class) {
            true => self.base,
            false => self.tree.classes.iter().find(|known| known.name.sym == class)?.base,
        };
        base.map(|base| base.sym)
    }

    /// Goes on from the name of a class to one inside of it, as in `Tree.Node`. In a method,
    /// `self.Node` means the same.
    pub(super) fn of_class(&mut self, name: Token, is_plain: bool) -> Token {
        if self.tree.nested.is_empty() || !self.is(Kind::Dot) {
            return name;
        }
        let mut found = name;
        let mut class = match self.own_object {
            _ if !is_plain => name.sym,
            Some(own) if own.written == name.sym && !self.files[self.file].hidden[own.hidden..].contains(&own.name) => {
                own.class
            }
            _ if self.files[self.file].hidden.contains(&name.sym) => return name,
            _ => self.meaning(name.sym),
        };
        while self.is(Kind::Dot)
            && let Some(own) = self.nested_in(class, self.ahead.sym)
        {
            self.advance();
            self.advance();
            found = Token { sym: own, hi: self.last, ..name };
            class = own;
        }
        found
    }

    /// Notes what the first parameter of a method is, right before its code.
    pub(super) fn note_own_object(&mut self, name: Name) {
        let hidden = self.here().hidden.len();
        let written = match self.tree.nested.is_empty() {
            true => name.sym,
            false => self.tree.symbols.known(self.tree.name(name)),
        };
        self.own_object = self.class_name.map(|class| OwnObject { name: name.sym, written, class, hidden });
    }

    /// Whether a name leads to classes that are inside of another one.
    pub(super) fn leads_to_nested(&self, name: Sym) -> bool {
        let known = &self.files[self.file].known;
        let class = known.get(&name).copied().unwrap_or(name);
        !self.tree.nested.is_empty()
            && (self.own_object.is_some_and(|own| own.written == name)
                || self.tree.nested.iter().any(|nested| nested.around == class))
    }

    /// Starts the body of a class. Returns what `leave_scope` needs.
    pub(super) fn enter_scope(&mut self, class: Sym) -> bool {
        self.scopes.push(Scope { class: Some(class), ..Scope::default() });
        std::mem::replace(&mut self.sees_scope, true)
    }

    pub(super) fn leave_scope(&mut self, sees: bool) {
        self.scopes.pop();
        self.sees_scope = sees;
    }

    fn add_to_scope(&mut self, name: Sym, own: Own) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.names.push((name, own));
        }
    }

    /// The lines below can use the variable of a value.
    pub(super) fn show_variable(&mut self, name: Sym, variable: Sym) {
        self.add_to_scope(name, Own::Name(variable));
    }

    /// The same for the default of an attribute.
    pub(super) fn show_default(&mut self, name: Sym, value: ExprId) {
        match self.tree[value] {
            Expr::Name(variable) => self.add_to_scope(name, Own::Name(variable)),
            _ if self.is_plain(value) => self.add_to_scope(name, Own::Value(value)),
            _ => {}
        }
    }

    /// What the name of a parameter stands for, which is never an attribute of the class around it.
    pub(super) fn meaning_of_parameter(&mut self, name: Sym) -> Sym {
        let sees = std::mem::take(&mut self.sees_scope);
        let own = self.meaning(name);
        self.sees_scope = sees;
        own
    }

    /// What a name stands for in the body of a class, if it belongs to that. A type can come before
    /// the class that it mentions, but isn't a value.
    pub(super) fn name_in_scope(&mut self, name: Sym) -> Option<Sym> {
        let scope = self.scopes.last_mut().filter(|_| self.sees_scope)?;
        if self.in_type {
            let class = scope.class?;
            return self.nested_in(class, name);
        }
        let own = scope.names.iter().rev().find(|known| known.0 == name)?.1;
        let Own::Name(own) = own else { return None };
        scope.used.push(self.last);
        Some(own)
    }

    /// The value of an attribute above, where nobody needs a variable for it.
    pub(super) fn value_in_scope(&mut self, name: Token) -> Option<ExprId> {
        let scope = self.scopes.last_mut().filter(|_| self.sees_scope && !self.in_type)?;
        let own = scope.names.iter().rev().find(|known| known.0 == name.sym)?.1;
        let Own::Value(value) = own else { return None };
        scope.used.push(self.last);
        let expr = match self.tree[value] {
            Expr::Unary(op, inner) => {
                let inner = self.add(self.tree[inner], name.lo);
                Expr::Unary(op, inner)
            }
            expr => expr,
        };
        Some(self.add(expr, name.lo))
    }

    /// Fails if a comprehension uses a name of the class around it. Only what it goes over first
    /// can do that.
    pub(super) fn check_scope(&self, all: Span, first: Span) -> Result<()> {
        let Some(scope) = self.scopes.last() else { return Ok(()) };
        let is_wrong = |&&at: &&u32| all.lo < at && at <= all.hi && !(first.lo < at && at <= first.hi);
        let Some(&at) = scope.used.iter().find(is_wrong) else { return Ok(()) };
        let before = self.source.text_before(at);
        let name = before.rsplit(|c: char| c != '_' && !c.is_alphanumeric()).next().unwrap_or(before);
        let span = Span::new(at - name.len() as u32, at);
        let title = format!("`{}` isn't defined in here", self.source.snippet(span));
        let problem = Diagnostic::new("E0303", title, span, "a name of the class around it");
        Err(Box::new(problem.help("a comprehension is like a function, which can't see the names of a class")))
    }
}
