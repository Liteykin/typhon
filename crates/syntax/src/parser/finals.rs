//! Variables with the type `Final`, which get their value once.
//!
//! Python doesn't look at that, so it is a mistake that only shows up later. Here, it's an error.

use super::*;
use std::collections::HashMap;

impl<'a> Parser<'a> {
    /// `name: Final = value` or `name: Final[int] = value`. Returns whether that is all there
    /// is of a type.
    pub(super) fn is_final(&mut self, target: &Target) -> bool {
        let is_final = self.is(Kind::Name) && self.helper(self.tok.sym) == Some(Helper::Final);
        if let (true, Target::Name(name)) = (is_final, target) {
            self.finals.push(*name);
        }
        is_final && self.ahead.kind == Kind::Assign
    }

    /// Fails if something else sets such a variable. A name means the same in all of
    /// its file, but each function has its own variables.
    pub(super) fn check_finals(&self) -> Result<()> {
        if self.finals.is_empty() {
            return Ok(());
        }
        let tree = &self.tree;
        let finals: HashMap<Sym, Name> = self.finals.iter().map(|&name| (name.sym, name)).collect();
        // The function around a statement, unless the variable belongs to the whole file.
        let owner = |at: usize, name: Sym| {
            let is_around = |f: &&Function| f.body.0.0 as usize <= at && at < f.body.1.0 as usize;
            let around = tree.functions.iter().filter(is_around).min_by_key(|f| f.body.1.0 - f.body.0.0)?;
            let body = &tree.stmts[range_of(around)];
            let is_global = |stmt: &Stmt| matches!(stmt.kind, StmtKind::Global(other) if other.sym == name);
            (!body.iter().any(is_global)).then_some(around.name.at)
        };
        let mut places: HashMap<Sym, Vec<(usize, Name)>> = HashMap::new();
        for (at, stmt) in tree.stmts.iter().enumerate() {
            let (StmtKind::Assign { target, .. }
            | StmtKind::AssignSame { target, .. }
            | StmtKind::Declare { target, .. }
            | StmtKind::Update { target, .. }
            | StmtKind::Named { target, .. }
            | StmtKind::For { target, .. }) = stmt.kind
            else {
                continue;
            };
            if finals.contains_key(&target.sym) {
                places.entry(target.sym).or_default().push((at, target));
            }
        }
        for name in &self.finals {
            let Some(places) = places.get(&name.sym).filter(|places| places.len() > 1) else { continue };
            let Some(own) = places.iter().find(|place| place.1.at == name.at) else { continue };
            let own = owner(own.0, name.sym);
            let is_same = |place: &&(usize, Name)| place.1.at != name.at && owner(place.0, name.sym) == own;
            if let Some((_, other)) = places.iter().find(is_same) {
                let title = format!("`{}` is `Final`, so it gets its value only once", tree.name(*name));
                let problem = Diagnostic::new("E0203", title, tree.name_span(*other), "this is another one");
                return Err(Box::new(problem.also(tree.name_span(*name), "declared here")));
            }
        }
        Ok(())
    }
}

fn range_of(function: &Function) -> std::ops::Range<usize> {
    function.body.0.0 as usize..function.body.1.0 as usize
}
