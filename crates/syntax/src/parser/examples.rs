//! Reads the examples from docstrings, see [`crate::examples`], as if the main file ended with
//! them. They differ from other code in two ways: an expression on its own shows its value, and
//! each `x = ...` can give `x` another type, because the examples were written for readers.

use super::*;

/// What the docstring that is being read has set so far.
#[derive(Default)]
pub(super) struct Shown {
    /// Its last example.
    example: Option<usize>,
    names: Vec<Sym>,
    /// How many functions there were before its own ones.
    functions: usize,
    /// What the names stood for before an example that shows an exception.
    before: Option<Vec<(Sym, Sym)>>,
}

impl<'a> Parser<'a> {
    /// Reads all examples, if the program runs them.
    pub(super) fn examples(&mut self) -> Result<()> {
        let library = self.source.module("doctest").filter(|&file| Source::is_library(file));
        let (Some(file), Some(library)) = (self.source.examples(), library) else { return Ok(()) };
        if !self.files[library].is_read() {
            return Ok(());
        }
        for name in crate::examples::NAMES {
            let own = self.of_library(library, name);
            let name = self.tree.symbols.known(name);
            self.files[Source::MAIN].known.insert(name, own);
        }
        let start = self.source.range(file).start as u32;
        self.lexer = Lexer::starting_at(self.source, file, start, self.source.without());
        self.shown = Some(Box::default());
        self.refill();
        self.statements()?;
        self.shown = None;
        self.renamed.clear();
        Ok(())
    }

    /// Notes which example the next statement belongs to.
    pub(super) fn next_example(&mut self) {
        let Some(shown) = &mut self.shown else { return };
        if self.depth == 0 {
            self.renamed.clear();
            **shown = Shown { functions: self.tree.functions.len() + 1, ..Shown::default() };
        }
        let Some((example, _)) = self.source.example_at(self.tok.lo) else { return };
        if shown.example.replace(example) != Some(example) {
            if let Some(before) = shown.before.take() {
                self.renamed = before;
            }
            if self.source.example(example).instead.is_some() {
                shown.before = Some(self.renamed.clone());
            }
        }
    }

    /// Whether this is what an example does, and not a function or a class in it.
    fn is_in_example(&self, at: u32) -> bool {
        self.shown.is_some() && !self.in_inner && self.class.is_none() && self.source.example_at(at).is_some()
    }

    /// The value of an expression on its own. In an example, somebody wants to see it.
    pub(super) fn show_value(&mut self, value: ExprId) -> ExprId {
        let span = self.tree.span(value);
        if !self.is_in_example(span.lo) {
            return value;
        }
        let library = self.source.module("doctest").expect("this is only for its examples");
        let callee = self.of_library(library, "_doctest_show");
        self.tree.args.push(Arg { name: None, value });
        let args = List { start: self.tree.args.len() as u32 - 1, len: 1 };
        let call = self.add(Expr::Call { callee, args }, span.lo);
        self.tree.expr_spans[call.index()] = span;
        call
    }

    /// The variable that an example sets with `x = ...`. If one before it did the same, this is
    /// another variable from here on. And what an example with an exception sets never gets there.
    pub(super) fn set_by_example(&mut self, name: Name) -> Name {
        // The function and the `try` are around it, and nothing else.
        if self.depth != 2 || !self.is_in_example(name.at) {
            return name;
        }
        let written = self.tree.symbols.known(self.lexer.snippet(self.tree.name_span(name)));
        let first = self.shown.as_ref().map_or(0, |shown| shown.functions);
        let uses = |function: &Function| {
            let (from, to) = function.exprs;
            self.tree.exprs[from as usize..to as usize]
                .iter()
                .any(|expr| matches!(*expr, Expr::Name(sym) | Expr::Call { callee: sym, .. } if sym == name.sym))
        };
        let is_used = self.tree.functions.iter().skip(first).any(uses);
        let Some(shown) = &mut self.shown else { return name };
        if shown.before.is_none() {
            if !shown.names.contains(&written) {
                shown.names.push(written);
                return name;
            }
            if is_used {
                // A function of an example can read it later, whatever it has by then.
                return name;
            }
        }
        let own = self.tree.symbols.fresh(self.tree.name(name));
        self.renamed.push((written, own));
        Name { sym: own, ..name }
    }

    /// The same for all of several targets.
    pub(super) fn several_by_example(&mut self, targets: &mut [(Target, Span)]) {
        if self.shown.is_none() {
            return;
        }
        for (target, _) in targets {
            match target {
                Target::Name(name) => *name = self.set_by_example(*name),
                Target::Rest(rest) => {
                    if let Target::Name(name) = **rest {
                        **rest = Target::Name(self.set_by_example(name));
                    }
                }
                Target::Several(targets) => self.several_by_example(targets),
                Target::Place(_) => {}
            }
        }
    }
}
