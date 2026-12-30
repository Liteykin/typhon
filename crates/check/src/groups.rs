//! Groups of exceptions. In Python, `BaseExceptionGroup.__new__` makes them of the two arguments of
//! the call, and an `__init__` only gets to see these.

use crate::forms::Form;
use crate::views::View;
use crate::walk::Checker;
use crate::{Ty, Types};
use typhon_base::{Diagnostic, Source};
use typhon_syntax::{Arg, Expr, ExprId, Function, Name, StmtKind, Sym, Tree};

impl Types {
    /// Whether the objects of a class are groups of exceptions.
    pub fn is_group(&self, tree: &Tree, class: u16) -> bool {
        self.is_exception(class)
            && self.above(class).any(|above| {
                let above = &tree.classes[above as usize];
                above.file as usize == Source::FUNCTIONS && tree.name(above.name) == "BaseExceptionGroup"
            })
    }

    /// Whether this `__init__` of a group is one of the library.
    pub fn makes_group(&self, tree: &Tree, class: u16, init: u32) -> bool {
        self.is_group(tree, class) && tree.functions[init as usize].file as usize == Source::FUNCTIONS
    }
}

impl Checker<'_, '_> {
    /// Whether a call makes a group of these arguments. Python wants exactly two of them, even if
    /// the class has an `__init__` that takes more.
    pub(crate) fn can_be_group(&mut self, id: ExprId, class: u16, init: u32, args: &[Arg]) -> bool {
        let tree = self.tree;
        if self.source.is_built_in(tree.span(id)) {
            return true;
        }
        if !self.out.known.makes_group(tree, class, init) && !self.starts_group(init) {
            let what = format!("{} whose `__init__` comes from another base is", self.a(Ty::Class(class)));
            let problem = Diagnostic::unsupported(&what, self.callee_span(id));
            self.report(problem.help("give the class an `__init__` of its own"));
            return false;
        }
        if let Some(arg) = args.iter().find(|arg| matches!(tree[arg.value], Expr::Spread(_))) {
            // An `__init__` with two parameters makes sure of the number.
            let takes_two = self.out.known.makes_group(tree, class, init) || self.code_of(init).params.len == 3;
            if !takes_two {
                let what = "unpacking the arguments of a group whose `__init__` can take more is";
                let problem = Diagnostic::unsupported(what, tree.span(arg.value));
                self.report(problem.help("write the message and the exceptions, one after the other"));
            }
            return takes_two;
        }
        let count = args.iter().filter(|arg| arg.name.is_none()).count();
        if count == 2 {
            return true;
        }
        let title = format!("`BaseExceptionGroup.__new__()` takes exactly 2 arguments ({count} given)");
        let problem = Diagnostic::new("E0205", title, tree.span(id), "");
        self.report(problem.help("only the message and the exceptions, without their names"));
        false
    }

    /// Whether `super().__init__(...)` in the program means the one of a group in the library.
    pub(crate) fn only_sees_group(&self, id: ExprId, base: Option<u16>, init: u32) -> bool {
        !self.source.is_built_in(self.tree.span(id))
            && base.is_some_and(|base| self.out.known.makes_group(self.tree, base, init))
    }

    /// Whether an `__init__` starts with making the group. One of a class that is no group itself
    /// doesn't, and only works if another one calls it.
    pub(crate) fn starts_group(&self, init: u32) -> bool {
        match self.tree[self.code_of(init).body.0].kind {
            StmtKind::Expr(call) => matches!(self.tree[call], Expr::Method { name: Sym::START_GROUP, .. }),
            _ => false,
        }
    }

    /// The class of the library that makes the group, for a class of the program.
    pub(crate) fn group_above(&self, class: u16) -> Option<u16> {
        let known = &self.out.known;
        if !known.is_group(self.tree, class) {
            return None;
        }
        let is_library = |&class: &u16| self.tree.classes[class as usize].file as usize == Source::FUNCTIONS;
        std::iter::successors(Some(class), |&class| known.classes[class as usize].base)
            .find(is_library)
            .filter(|&above| above != class)
    }

    /// Notes whether a function of the library that makes a group gets a list or a tuple, because
    /// `repr` shows that.
    pub(crate) fn note_form(&mut self, function: &Function, args: &[Arg]) {
        let params = self.tree.params(function);
        if params.last().is_none_or(|last| last.name.sym != Sym::FORM) {
            return;
        }
        let Some(arg) = args.last().filter(|arg| !matches!(self.tree[arg.value], Expr::Name(Sym::FORM))) else {
            return;
        };
        let form = match self.form_of(self.out.types[arg.value.index()]) {
            _ if self.is_open_view(arg.value) => {
                if let (Expr::Name(name), Some(current)) = (self.tree[arg.value], self.current) {
                    self.shown_groups.push((current, name, arg.value));
                }
                None
            }
            form => form,
        };
        self.out.forms.insert(arg.value, number_of(form));
    }

    /// Finds out whether a group is made of a list or a tuple if that comes from a parameter.
    pub(crate) fn look_at_groups(&mut self, number: u32, function: &Function, views: &[(Name, View, u32)]) {
        for at in 0..self.shown_groups.len() {
            let (current, name, value) = self.shown_groups[at];
            if let Some(&(param, ..)) = views.iter().find(|view| current == number && view.0.sym == name) {
                let form = self.form_given(number, function, param);
                self.out.forms.insert(value, number_of(form));
            }
        }
    }
}

/// How the library writes it.
fn number_of(form: Option<Form>) -> i64 {
    match form {
        Some(Form::List) => 1,
        Some(Form::Row) => 2,
        _ => 3,
    }
}
