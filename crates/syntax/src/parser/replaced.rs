//! `warnings.showwarning = show`, which puts another function in the place of one in the library.
//!
//! A program that does this gets the function from a variable each time.

use super::*;

/// A function that a program can replace.
#[derive(Clone, Copy)]
pub(super) struct Replaced {
    /// How a program writes it, with its module.
    whole: &'static str,
    /// The variable that has it, the function that sets that one, and both as a text.
    variable: &'static str,
    setter: &'static str,
    pub names: &'static str,
}

const ALL: [Replaced; 2] = [
    Replaced {
        whole: "warnings.formatwarning",
        variable: "_formatwarning",
        setter: "_set_formatwarning",
        names: "_formatwarning _set_formatwarning",
    },
    Replaced {
        whole: "warnings.showwarning",
        variable: "_showwarning",
        setter: "_set_showwarning",
        names: "_showwarning _set_showwarning",
    },
];

/// Those that a text replaces.
pub(super) fn all_in(text: &str) -> impl Iterator<Item = Replaced> {
    ALL.into_iter().filter(|one| redirected::place_set(text, one.whole).is_some())
}

impl Parser<'_> {
    /// The variable for a function in a file of the library that the program replaces.
    pub(super) fn replaced(&mut self, file: usize, name: Sym) -> Option<Sym> {
        if self.replaced.is_empty() || self.in_library {
            return None;
        }
        let module = &self.source.files()[file].module;
        let is_it = |one: &&Replaced| one.whole.split_once('.') == Some((module, self.tree.symbols.name(name)));
        let variable = self.replaced.iter().find(is_it)?.variable;
        Source::is_library(file).then(|| self.of_library(file, variable))
    }

    /// `warnings.showwarning = show`, from the `=` on, if that is what stands before it.
    pub(super) fn replace(&mut self, id: StmtId, target: ExprId) -> Result<bool> {
        let Expr::Name(sym) = self.tree[target] else { return Ok(false) };
        if self.in_library || !self.is(Kind::Assign) {
            return Ok(false);
        }
        for one in self.replaced.clone() {
            let (module, _) = one.whole.split_once('.').expect("it has a module");
            let Some(file) = self.source.module(module).filter(|&file| self.files[file].is_read()) else { continue };
            if self.of_library(file, one.variable) != sym {
                continue;
            }
            self.advance();
            let value = self.expression()?;
            if self.is(Kind::Assign) {
                return unsupported("setting this and something else at once is", self.span());
            }
            let setter = self.of_library(file, one.setter);
            let call = self.call_with(setter, &[value], self.tree.span(target).lo);
            self.close(id, StmtKind::Expr(call));
            return Ok(true);
        }
        Ok(false)
    }
}
