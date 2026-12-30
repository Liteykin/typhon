//! Code that `timeit` measures. Nobody needs its results, and it often works with values that
//! are written in the code, so without these barriers LLVM would leave nothing to measure.

use crate::Program;
use crate::build::{Builder, UNSET};
use typhon_base::{Set, Source};
use typhon_ir::*;
use typhon_syntax::STATEMENT;

/// The function of the library that has the loop.
const ROUNDS: &str = "_timeit_rounds";

impl Program<'_, '_> {
    /// The functions whose own code is measured: the loop, and what it calls directly.
    pub fn find_measured(&self) -> Set {
        let mut measured = Set::default();
        for (function, code) in (0..).zip(&self.tree.functions) {
            let is_library = Source::is_library(code.file as usize);
            if self.tree.name(code.name) == if is_library { ROUNDS } else { STATEMENT } {
                measured.insert(function);
                let called = self.checked.calls.calls(function).iter();
                called.filter(|&&f| !self.is_of_library(f)).for_each(|&f| measured.insert(f));
            }
        }
        measured
    }

    /// Whether the program measures anything.
    pub fn is_measuring(&self) -> bool {
        self.measured != Set::default()
    }

    pub fn is_of_library(&self, function: u32) -> bool {
        let code = self.tree.functions.get(function as usize);
        code.is_some_and(|code| Source::is_library(code.file as usize))
    }
}

impl Builder<'_, '_, '_> {
    /// Whether the code that is being added is measured.
    pub fn is_measured(&self) -> bool {
        self.program.measured.has(self.scope.function)
    }

    /// Makes sure that a value is computed, although nothing uses it.
    pub fn keep(&mut self, value: Val) {
        match self.f.ty(value) {
            Type::Value(shape) => {
                let count = self.program.layouts()[shape.0 as usize].fields().len() as u32;
                for index in 0..count {
                    let part = self.field(value, index);
                    self.keep(part);
                }
            }
            Type::Int | Type::Bool => {
                let value = self.widen(value);
                self.routine(Routine::KeepInt, &[value], Type::Nothing);
            }
            Type::Float => _ = self.routine(Routine::KeepFloat, &[value], Type::Nothing),
            Type::Ref(_) => _ = self.routine(Routine::KeepObject, &[value], Type::Nothing),
            Type::Byte | Type::Word | Type::Address | Type::Nothing => {}
        }
    }

    /// The same value, but the code after this can't know which one it is.
    pub fn hide(&mut self, value: Val) -> Val {
        match self.f.ty(value) {
            Type::Value(shape) => {
                let count = self.program.layouts()[shape.0 as usize].fields().len() as u32;
                let parts: Vec<Val> = (0..count)
                    .map(|index| {
                        let part = self.field(value, index);
                        self.hide(part)
                    })
                    .collect();
                self.group(shape, &parts)
            }
            Type::Int => self.routine(Routine::HideInt, &[value], Type::Int),
            Type::Bool => {
                let value = self.widen(value);
                let (hidden, zero) = (self.routine(Routine::HideInt, &[value], Type::Int), self.int(0));
                self.compare_ints(Order::Ne, hidden, zero)
            }
            Type::Float => self.routine(Routine::HideFloat, &[value], Type::Float),
            _ => {
                // What is in the object can be different after this.
                self.keep(value);
                value
            }
        }
    }

    /// Keeps what the variables of a statement have in the end.
    pub fn keep_variables(&mut self) {
        let variables = &self.program.checked.functions[self.scope.function as usize];
        for slot in self.scope.base as usize..self.scope.base as usize + variables.len() {
            if self.vars[slot] != UNSET {
                self.keep(self.vars[slot]);
            }
        }
    }
}
