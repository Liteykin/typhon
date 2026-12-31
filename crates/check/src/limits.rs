//! What is known about the depth of calls where a program sets its limit. Python refuses a limit
//! that the program has reached already.

use crate::flow::ModuleCall;
use crate::walk::Checker;
use typhon_base::Source;
use typhon_syntax::{Expr, ExprId, Function, Gives, Way};

/// How to find out how deep the program is when it calls `sys.setrecursionlimit`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Depth {
    /// Only the code of the main file calls it, so it is always the same.
    Module,
    /// By counting all calls.
    Counted,
    /// Not at all: Python has calls of its own on the way.
    Unknown,
}

impl Checker<'_, '_> {
    /// Finds that out, once it is known which function calls which.
    pub(crate) fn find_depth(&self) -> Depth {
        let tree = self.tree;
        let (library, own) = tree.functions.split_at(tree.prelude.functions as usize);
        let is_it = |f: &Function| tree.name(f.name) == "setrecursionlimit";
        let Some(it) = library.iter().position(is_it) else { return Depth::Module };
        let module = tree.functions.len() as u32;
        // Whether a function leads to it. What a function calls comes before that one.
        let mut leads = vec![false; tree.functions.len() + 1];
        leads[it] = true;
        let calls = &self.out.calls;
        for group in calls.groups(module) {
            if group.iter().any(|&function| calls.calls(function).iter().any(|&callee| leads[callee as usize])) {
                group.iter().for_each(|&function| leads[function as usize] = true);
            }
        }
        let by_library = leads[..library.len()].iter().enumerate().any(|(function, &leads)| leads && function != it);
        let mut leading = own.iter().zip(&leads[library.len()..]).filter(|(_, leads)| **leads);
        let is_deeper = |call: &ModuleCall| leads[call.callee as usize] && self.runs_deeper(call.expr);
        if by_library || self.module_calls.iter().any(is_deeper) {
            return Depth::Unknown;
        }
        match leading.next() {
            None => Depth::Module,
            Some(first) if leading.chain([first]).all(|(function, _)| self.is_only_called(function)) => Depth::Counted,
            Some(_) => Depth::Unknown,
        }
    }

    /// Whether nothing but a call in the program runs a function. Python has functions of its own that
    /// call the others, such as the `__init__` of a dataclass and the class of an enum.
    fn is_only_called(&self, function: &Function) -> bool {
        let name = self.tree.name(function.name);
        let class = function.class.map(|class| &self.tree.classes[class as usize]);
        match name {
            "__init__" => class.is_some_and(|class| class.generic.is_none() && !class.is_enum()),
            "__call__" | "__enter__" | "__exit__" => true,
            _ => {
                let is_made = function.remarks.is_hidden && !function.remarks.is_split;
                !is_made && !name.starts_with('<') && !(name.starts_with('_') && name.ends_with('_'))
            }
        }
    }

    /// Whether a call in the code of a module is deeper than that: in an `import`, the body of a class
    /// or a generator.
    fn runs_deeper(&self, call: ExprId) -> bool {
        let tree = self.tree;
        let (at, number) = (tree.span(call).lo, call.index() as u32);
        // A call is before whatever it is a part of.
        let is_around = |id: ExprId| {
            matches!(tree[id], Expr::Comprehension { gives: Gives::Each(Way::Generator | Way::Lambda), .. })
                && (tree.span(id).lo..tree.span(id).hi).contains(&at)
        };
        self.source.file_of(at) != Source::MAIN
            || tree.classes.iter().any(|class| (class.start..class.end).contains(&number))
            || (call.index() + 1..tree.exprs.len()).map(ExprId::new).any(is_around)
    }
}
