//! The functions that the compiler writes for what a program looks up by a name. Each look finds
//! out again what belongs into them, because it can know more about the classes than the last one.

use crate::by_name::{How, Named, What};
use crate::walk::Checker;
use crate::{Signature, Ty};
use std::collections::HashSet;
use typhon_base::{Diagnostic, Source, Span};
use typhon_syntax::{Arg, Do, ExprId, List, Sym, Tree};

/// What such a function is for, and what it takes.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Asked {
    pub what: What,
    pub how: How,
    pub name: Named,
    pub takes: Vec<Ty>,
}

/// What it returns, and what is in it.
pub(crate) type Answer = Result<(Ty, Vec<Do>), Diagnostic>;

struct Function {
    asked: Asked,
    returns: Ty,
    body: Vec<Do>,
    /// Where the program first needs it.
    span: Span,
    /// Its number in the tree.
    number: Option<u32>,
    /// Whether the tree has another body.
    is_new: bool,
    /// Whether it was in the library before, with nothing useful in it.
    is_filled: bool,
    /// Whether this look found a call of it.
    is_used: bool,
}

#[derive(Default)]
pub(crate) struct Written {
    all: Vec<Function>,
    /// What becomes a call of one of them.
    calls: Vec<(ExprId, usize, Vec<ExprId>)>,
    /// Each `super()` that stands for the object itself there, and the name of that.
    selves: Vec<(ExprId, Sym)>,
}

/// The function of the library that stands for all of these, so that they have a place in a file.
const PLACE: &str = "_missing";

impl Written {
    fn with_number(&self, number: u32) -> Option<&Function> {
        self.all.iter().find(|function| function.number == Some(number))
    }

    /// Nobody has called any of them yet.
    pub fn start(&mut self) {
        self.all.iter_mut().for_each(|function| function.is_used = function.is_filled);
    }

    /// Where the program asks for what this function does, if the compiler wrote all of it.
    pub fn asked_at(&self, number: u32) -> Option<(Span, &'static str)> {
        let function = self.with_number(number).filter(|function| !function.is_filled)?;
        let what = match function.asked.what {
            What::Make => "calling each class that this can be is",
            _ => "asking each class that this can have for this name is",
        };
        Some((function.span, what))
    }

    pub fn has(&self, number: u32) -> bool {
        self.with_number(number).is_some()
    }

    pub fn numbers(&self) -> impl Iterator<Item = u32> {
        self.all.iter().filter_map(|function| function.number)
    }

    pub fn is_itself(&mut self, id: ExprId, name: Sym) {
        self.selves.push((id, name));
    }

    /// Adds the functions and their calls to the tree. Those that no part of the program needs
    /// any more get into `gone`, with what is inside of them.
    pub fn apply(&mut self, tree: &mut Tree, gone: &mut HashSet<u32>) {
        for function in &mut self.all {
            let number = *function.number.get_or_insert_with(|| {
                let is_it = |code: &&typhon_syntax::Function| tree.name(code.name) == PLACE;
                let place = tree.functions.iter().find(is_it).expect("the library has it").name;
                tree.new_function(place, function.asked.takes.len())
            });
            if std::mem::take(&mut function.is_new) {
                gone.extend(tree.write_function(number, &function.body));
                if function.is_used {
                    gone.remove(&number);
                } else {
                    gone.insert(number);
                }
            }
        }
        for (id, name) in std::mem::take(&mut self.selves) {
            tree.exprs[id.index()] = typhon_syntax::Expr::Name(name);
        }
        for (id, function, args) in std::mem::take(&mut self.calls) {
            let number = self.all[function].number.expect("each has one by now");
            let args: List = tree.keep_args(&args);
            tree.exprs[id.index()] =
                typhon_syntax::Expr::Call { callee: tree.functions[number as usize].name.sym, args };
        }
    }
}

impl Checker<'_, '_> {
    /// What the compiler knows about a function that it wrote.
    pub(crate) fn written_signature(&self, number: u32) -> Option<Signature> {
        let function = self.lessons.written.with_number(number)?;
        Some(Signature { params: function.asked.takes.clone(), returns: Some(function.returns), like: None })
    }

    /// Makes a call of such a function out of an expression, unless it is that already.
    pub(crate) fn call_written(&mut self, id: ExprId, asked: Asked, args: &[ExprId]) -> Ty {
        if let Some(place) = self.write(asked, self.tree.span(id)) {
            self.lessons.written.calls.push((id, place, args.to_vec()));
            self.lessons.is_new = true;
        }
        Ty::Unknown
    }

    /// The number of such a function, which it has once a look is over, and what it returns.
    pub(crate) fn function_for(&mut self, asked: Asked, span: Span) -> Option<(u32, Ty)> {
        let place = self.write(asked, span)?;
        let function = &self.lessons.written.all[place];
        Some((function.number?, function.returns))
    }

    /// The place of such a function, which is a new one if there is none for these types.
    fn write(&mut self, asked: Asked, span: Span) -> Option<usize> {
        if asked.takes.contains(&Ty::Unknown) {
            return None;
        }
        let known = self.lessons.written.all.iter().position(|function| function.asked == asked && !function.is_filled);
        let place = match known {
            Some(place) => place,
            None => {
                let (returns, body) = match self.answer_for(&asked, span) {
                    Ok(answer) => answer,
                    Err(problem) => {
                        self.report(problem);
                        return None;
                    }
                };
                self.lessons.written.all.push(Function {
                    asked,
                    returns,
                    body,
                    span,
                    number: None,
                    is_new: true,
                    is_filled: false,
                    is_used: true,
                });
                self.lessons.is_new = true;
                self.lessons.written.all.len() - 1
            }
        };
        self.lessons.written.all[place].is_used = true;
        Some(place)
    }

    /// Writes what is in a function of the library for the types that it has here.
    pub(crate) fn write_into(&mut self, number: u32, asked: Asked) {
        let span = self.tree.functions[number as usize].header;
        if let Ok((returns, body)) = self.answer_for(&asked, span) {
            let number = Some(number);
            self.lessons.written.all.push(Function {
                asked,
                returns,
                body,
                span,
                number,
                is_new: true,
                is_filled: true,
                is_used: true,
            });
            self.lessons.is_new = true;
        }
    }

    /// A call of a function that the compiler wrote. The types of its arguments can be others
    /// than in the look before.
    pub(crate) fn call_again(&mut self, id: ExprId, number: u32, args: &[Arg]) -> Option<Ty> {
        let is_it = |function: &&mut Function| function.number == Some(number) && !function.is_filled;
        let function = self.lessons.written.all.iter_mut().find(is_it)?;
        function.is_used = true;
        let Asked { what, how, name, takes } = function.asked.clone();
        let values: Vec<ExprId> = args.iter().map(|arg| arg.value).collect();
        let mut types: Vec<Ty> = values.iter().map(|&value| self.value(value)).collect();
        types[0] = self.settle(values[0]);
        let asked = Asked { takes: self.taken_by_name(what, &name, &types), what, how, name };
        if asked.takes.contains(&Ty::Unknown) {
            return Some(Ty::Unknown);
        }
        if asked.takes != takes {
            return Some(self.call_written(id, asked, &values));
        }
        Some(self.call_known(id, number, args))
    }

    /// Writes the functions again whose answers have changed.
    pub(crate) fn write_again(&mut self) {
        for place in 0..self.lessons.written.all.len() {
            let function = &mut self.lessons.written.all[place];
            if !function.is_used {
                function.is_new = !std::mem::take(&mut function.body).is_empty();
                self.lessons.is_new |= function.is_new;
                continue;
            }
            let (asked, span) = (function.asked.clone(), function.span);
            match self.answer_for(&asked, span) {
                Ok((returns, body)) => {
                    let function = &mut self.lessons.written.all[place];
                    if function.returns != returns || function.body != body {
                        (function.returns, function.body, function.is_new) = (returns, body, true);
                        self.lessons.is_new = true;
                    }
                }
                Err(problem) => self.report(problem),
            }
        }
    }

    /// The function of the library with this name.
    pub(crate) fn library_name(&self, name: &str) -> Sym {
        self.function_of_file(Source::VALUES, name)
    }

    /// The same for one in a module.
    pub(crate) fn function_in(&self, module: &str, name: &str) -> Sym {
        self.function_of_file(self.source.module(module).expect("the library has it"), name)
    }

    pub(crate) fn function_of_file(&self, file: usize, name: &str) -> Sym {
        let is_it = |function: &&typhon_syntax::Function| {
            self.tree.name(function.name) == name && self.source.file_of(function.name.at) == file
        };
        let functions = &self.tree.functions[..self.tree.prelude.functions as usize];
        functions.iter().find(is_it).unwrap_or_else(|| panic!("the library lacks `{name}`")).name.sym
    }
}
