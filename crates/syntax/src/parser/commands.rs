//! Methods that the library finds by their names, such as `do_quit` of a shell that is based on
//! `cmd.Cmd`, or `do_GET` of a request handler. Such a class gets two more methods:
//!
//! ```python
//! def _commands(self) -> str:
//!     return "do_quit\0Ends the shell.\0" + super()._commands()
//!
//! def _command(self, name: str, line: str) -> bool | None:
//!     if name == "do_quit":
//!         return _told(self.do_quit(line))
//!     return super()._command(name, line)
//! ```

use super::*;

/// A class of the library that finds methods, and how the names of those start. The flag says
/// whether they take the rest of the line.
struct Finder {
    module: &'static str,
    class: &'static str,
    starts: &'static [(&'static str, bool)],
}

const FINDERS: [Finder; 2] = [
    Finder { module: "cmd", class: "Cmd", starts: &[("do_", true), ("help_", false)] },
    Finder { module: "http.server", class: "BaseHTTPRequestHandler", starts: &[("do_", false)] },
];

impl Parser<'_> {
    /// Which of them a class with this base belongs to.
    fn finder(&mut self, base: Option<Name>) -> Option<usize> {
        let base = base?;
        let place = self.tree.classes.iter().position(|class| class.name.sym == base.sym);
        let known = place.and_then(|place| self.finding.iter().find(|known| known.0 == place as u32));
        let own = known.map(|known| known.1);
        own.or_else(|| FINDERS.iter().position(|finder| self.is_from(base.sym, finder.module, finder.class)))
    }

    /// Writes the two methods, if the library looks for some of this class. `first` is its first
    /// own function.
    pub(super) fn write_commands(&mut self, class: Name, base: Option<Name>, first: u32) {
        if self.in_library {
            return;
        }
        let number = self.tree.classes.len() as u32;
        let Some(kind) = self.finder(base) else { return };
        self.finding.push((number, kind));
        let own = (first..self.tree.functions.len() as u32).filter(|&function| {
            let code = &self.tree.functions[function as usize];
            code.class == Some(number) && code.inner.is_none()
        });
        let mut methods: Vec<u32> = own.collect();
        let others = self.tree.more_bases.iter().filter(|more| more.0 == number);
        for base in others.map(|more| more.1).collect::<Vec<_>>() {
            let place = self.tree.classes.iter().position(|class| class.name.sym == base.sym);
            if let Some(place) = place.filter(|&place| !self.finding.iter().any(|known| known.0 == place as u32)) {
                methods.extend(self.methods_of_tests(place as u32));
            }
        }
        let mut named: Vec<(Sym, u32)> = vec![];
        named.extend(methods.iter().map(|&method| (self.tree.functions[method as usize].name.sym, method)));
        // `do_q = do_quit`
        for &(_, name, method) in self.tree.same_methods.iter().filter(|same| same.0 == number) {
            let known = self.tree.functions.iter().rposition(|function| function.name.sym == method);
            named.extend(known.map(|known| (name.sym, known as u32)));
        }
        let mut found: Vec<(Sym, bool)> = vec![];
        let mut told = String::new();
        for (name, function) in named {
            let text = self.tree.symbols.name(name);
            let start = FINDERS[kind].starts.iter().find(|start| text.starts_with(start.0));
            if let Some(&(_, takes_line)) = start.filter(|_| !found.iter().any(|known| known.0 == name)) {
                told += &format!("{text}\0{}\0", self.docs_of(&self.tree.functions[function as usize]));
                found.push((name, takes_line));
            }
        }
        if !found.is_empty() {
            self.write_names(class.at, told);
            self.write_choice(class.at, kind, &found);
        }
    }

    fn docs_of(&self, code: &Function) -> String {
        let StmtKind::Expr(value) = self.tree.stmts[code.body.0.0 as usize].kind else { return String::new() };
        let Expr::Str(text) = self.tree[value] else { return String::new() };
        self.tree.texts[text as usize].to_string()
    }

    fn text_made(&mut self, text: String, at: u32) -> ExprId {
        self.tree.texts.push(text.into());
        self.add(Expr::Str(self.tree.texts.len() as u32 - 1), at)
    }

    /// What only the library can call a method, whatever else a program has.
    fn name_in_library(&mut self, name: &'static str) -> Sym {
        let name = self.tree.symbols.known(name);
        self.private(name)
    }

    /// `object.name(...)`
    fn method_with(&mut self, object: ExprId, name: Sym, values: &[ExprId], at: u32) -> ExprId {
        let start = self.tree.args.len() as u32;
        let all = [&[object], values].concat();
        self.tree.args.extend(all.iter().map(|&value| Arg { name: None, value }));
        self.add(Expr::Method { name, args: List { start, len: all.len() as u32 } }, at)
    }

    fn itself_at(&mut self, at: u32) -> Param {
        let name = Name { sym: self.tree.symbols.fresh("self"), at };
        Param { name, ty: None, default: None, given: Given::ByPlaceOrName }
    }

    fn write_names(&mut self, at: u32, told: String) {
        let name = self.name_in_library("_commands");
        let made = self.start_made(name, at);
        let itself = self.itself_at(at);
        let returns = self.add(Expr::Name(Sym::of(Builtin::Str)), at);
        let exprs = self.tree.exprs.len() as u32;
        let id = self.open();
        let own = self.text_made(told, at);
        let above = self.call_with(Sym::of(Builtin::Super), &[], at);
        let rest = self.method_with(above, name, &[], at);
        let value = self.add(Expr::Binary(BinaryOp::Add, own, rest), at);
        self.close(id, StmtKind::Return(Some(value)));
        self.end_made(made, &[itself], returns, exprs, Some(MethodKind::Object));
    }

    fn write_choice(&mut self, at: u32, kind: usize, found: &[(Sym, bool)]) {
        let file = self.source.module(FINDERS[kind].module).expect("the class has a base from there");
        let told = self.of_library(file, "_told");
        let method = self.name_in_library("_command");
        let made = self.start_made(method, at);
        let itself = self.itself_at(at);
        let [name, line] = ["name", "line"].map(|text| {
            let name = Name { sym: self.tree.symbols.fresh(text), at };
            let ty = self.add(Expr::Name(Sym::of(Builtin::Str)), at);
            Param { name, ty: Some(ty), default: None, given: Given::ByPlaceOrName }
        });
        let (bool, none) = (self.add(Expr::Name(Sym::of(Builtin::Bool)), at), self.add(Expr::NoneValue, at));
        let returns = self.add(Expr::Binary(BinaryOp::Or, bool, none), at);
        let exprs = self.tree.exprs.len() as u32;
        for &(sym, takes_line) in found {
            let id = self.open();
            let left = self.add(Expr::Name(name.name.sym), at);
            let right = self.text_made(self.tree.symbols.name(sym).to_string(), at);
            let test = self.add(Expr::Compare(CompareOp::Eq, left, right), at);
            let inner = self.open();
            let object = self.add(Expr::Name(itself.name.sym), at);
            let rest = takes_line.then(|| self.add(Expr::Name(line.name.sym), at));
            let called = self.method_with(object, sym, rest.as_slice(), at);
            let value = self.call_with(told, &[called], at);
            self.close(inner, StmtKind::Return(Some(value)));
            self.close(id, StmtKind::If { test, other: self.next_stmt() });
        }
        let id = self.open();
        let above = self.call_with(Sym::of(Builtin::Super), &[], at);
        let values = [name, line].map(|param| self.add(Expr::Name(param.name.sym), at));
        let value = self.method_with(above, method, &values, at);
        self.close(id, StmtKind::Return(Some(value)));
        self.end_made(made, &[itself, name, line], returns, exprs, Some(MethodKind::Object));
    }
}
