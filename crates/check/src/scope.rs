//! What names mean. Python looks in the function first, then in the module, then among
//! the built-in names. Here each of those is one step in an array.

use crate::Ty;
use typhon_syntax::{Builtin, ExprId, Name, Sym, Symbols};

/// What a name refers to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Use {
    /// A variable of the current function.
    Local(u32),
    /// A variable of the module.
    Global(u32),
    Function(u32),
    Class(u16),
    Builtin(Builtin),
    Nothing,
}

#[derive(Clone, Debug)]
pub struct Variable {
    pub sym: Sym,
    pub ty: Option<Ty>,
    /// A module variable that functions read, so it can't live in a register.
    pub shared: bool,
    /// A module variable that functions set, so it can change in any call.
    pub outer: bool,
    /// Its type was written down, rather than taken from its first value.
    pub declared: bool,
    /// No name refers to it: it stands for a class or an attribute, or belongs to a
    /// comprehension.
    pub hidden: bool,
    pub(crate) reported: bool,
    /// Where it got its type, or where it is first set.
    pub first: u32,
    /// The value that decided the type, when it wasn't declared.
    pub value: Option<ExprId>,
    /// If functions inside of this one share it, the class of the object that has its value.
    pub cell: Option<u32>,
    /// Where its type is written.
    pub written: Option<ExprId>,
    /// If some code needs it where it might not be set: a tuple that says whether it is, and what
    /// it has. The type of that is known in the end.
    pub loose: Option<Ty>,
    /// Some `del` takes it away, so nothing says where it is set.
    pub(crate) is_deleted: bool,
}

impl Variable {
    pub(crate) fn new(name: Name) -> Variable {
        let (sym, first) = (name.sym, name.at);
        let (shared, outer, declared, hidden, reported, is_deleted) = Default::default();
        let (value, cell, written, loose) = Default::default();
        Variable {
            sym,
            ty: None,
            shared,
            outer,
            declared,
            hidden,
            reported,
            first,
            value,
            cell,
            written,
            loose,
            is_deleted,
        }
    }

    pub(crate) fn hidden(name: Name) -> Variable {
        Variable { hidden: true, ..Variable::new(name) }
    }

    pub fn name(&self) -> Name {
        Name { sym: self.sym, at: self.first }
    }
}

/// The meaning of every name outside of functions.
pub struct Scope(Vec<Use>);

impl Scope {
    pub(crate) fn new(symbols: &Symbols) -> Scope {
        let mut names = vec![Use::Nothing; symbols.len()];
        for &builtin in Builtin::ALL {
            names[Sym::of(builtin).0 as usize] = Use::Builtin(builtin);
        }
        Scope(names)
    }

    #[inline]
    pub(crate) fn set(&mut self, sym: Sym, meaning: Use) {
        self.0[sym.0 as usize] = meaning;
    }

    #[inline]
    pub fn get(&self, sym: Sym) -> Use {
        self.0[sym.0 as usize]
    }
}

/// What a name referred to before [`Locals::shadow`].
pub struct Shadow(Sym, (u32, u32));

impl Shadow {
    pub fn is_for(&self, sym: Sym) -> bool {
        self.0 == sym
    }
}

/// The variables of the function that is being looked at. Moving on to the next
/// function takes no time, because entries of earlier ones don't count any more.
pub struct Locals {
    /// For each name: the function it was entered for, and its number there.
    slots: Vec<(u32, u32)>,
    current: u32,
}

impl Locals {
    pub fn new(symbols: &Symbols) -> Locals {
        Locals { slots: vec![(0, 0); symbols.len()], current: 1 }
    }

    /// Starts an empty function.
    pub fn clear(&mut self) {
        self.current += 1;
    }

    #[inline]
    pub fn set(&mut self, sym: Sym, number: u32) {
        self.slots[sym.0 as usize] = (self.current, number);
    }

    /// Lets a name refer to another variable for a while. [`Locals::restore`] ends that.
    pub fn shadow(&mut self, sym: Sym, number: u32) -> Shadow {
        Shadow(sym, std::mem::replace(&mut self.slots[sym.0 as usize], (self.current, number)))
    }

    pub fn restore(&mut self, shadow: Shadow) {
        self.slots[shadow.0.0 as usize] = shadow.1;
    }

    #[inline]
    pub fn get(&self, sym: Sym) -> Option<u32> {
        let (function, number) = self.slots[sym.0 as usize];
        (function == self.current).then_some(number)
    }

    /// Enters the variables of a checked function.
    pub fn enter(&mut self, variables: &[Variable]) {
        self.clear();
        variables.iter().enumerate().filter(|(_, v)| !v.hidden).for_each(|(i, v)| self.set(v.sym, i as u32));
    }

    #[inline]
    pub fn resolve(&self, scope: &Scope, sym: Sym) -> Use {
        self.get(sym).map_or_else(|| scope.get(sym), Use::Local)
    }
}
