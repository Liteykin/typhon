//! Files of the program that a function imports.
//!
//! Python runs such a file when the function gets there for the first time. Its statements can't
//! stand inside of a function here, so it is read before the function. Nobody can tell the
//! difference if the file does nothing but define things, and no other file is accepted.

use super::*;

/// A file that is read before the statement at some place, because of an import in there.
#[derive(Clone, Copy)]
pub(super) struct Early {
    file: usize,
    import: Span,
    before: u32,
}

impl Parser<'_> {
    /// Starts again with a file that a function needs, or some other block.
    #[cold]
    pub(super) fn need_early(&mut self, file: usize, import: Span) -> Result<()> {
        self.needs = Some(Need::Early(Early { file, import, before: self.outermost }));
        fail("this needs a file that has to be read first", import, "")
    }

    /// Reads a statement that isn't in any block, and the files that it needs early.
    pub(super) fn outer_statement(&mut self) -> Result<()> {
        self.outermost = self.tok.lo;
        for Early { file, import, before } in self.early.clone() {
            if before != self.outermost {
                continue;
            }
            let start = self.next_stmt();
            self.read_once(file, import)?;
            self.outermost = before;
            // A statement with a mistake isn't complete.
            if self.problems.is_empty()
                && let Some(loud) = self.first_loud(import, start, self.next_stmt())
            {
                return Err(too_early(import, loud));
            }
        }
        self.statement()
    }

    /// Fails if somebody sets a variable that one of these files has copied from another one. The
    /// time of the copy makes a difference then.
    pub(super) fn check_copied(&self) -> Result<()> {
        for &(import, name, place) in &self.copied {
            let sets = |stmt: &&Stmt| match stmt.kind {
                StmtKind::Assign { target, .. }
                | StmtKind::AssignSame { target, .. }
                | StmtKind::Declare { target, value: Some(_), .. }
                | StmtKind::Update { target, .. }
                | StmtKind::For { target, .. }
                | StmtKind::Named { target, .. } => target.sym == name,
                _ => false,
            };
            if self.tree.stmts.iter().filter(sets).count() > 1 {
                return Err(too_early(import, place));
            }
        }
        Ok(())
    }

    /// The first of these statements that does more than to define something.
    fn first_loud(&mut self, import: Span, start: StmtId, end: StmtId) -> Option<Span> {
        let (mut at, mut own, mut used) = (start, vec![], vec![]);
        while at < end {
            let Stmt { kind, end: after } = self.tree[at];
            let (is_quiet, next) = match kind {
                StmtKind::Pass | StmtKind::Declare { value: None, .. } => (true, after),
                StmtKind::Def(_) => (true, after),
                // What is in there comes next.
                StmtKind::Class(_) => (true, StmtId(at.0 + 1)),
                StmtKind::Assign { target, value } | StmtKind::Declare { target, value: Some(value), .. } => {
                    own.push((self.source.file_of(target.at), target.sym));
                    (self.is_quiet(value, &mut used), after)
                }
                StmtKind::Expr(value) => (self.adds_folder(value) || self.is_quiet(value, &mut used), after),
                // `if __name__ == "__main__":` in a file that isn't the program
                StmtKind::If { test, other } if matches!(self.tree[test], Expr::Bool(false)) => (true, other),
                _ => (false, after),
            };
            let place = self.tree.stmt_span(at);
            if !is_quiet {
                return Some(place);
            }
            let file = self.source.file_of(place.lo);
            let others = used.drain(..).filter(|&name| !own.contains(&(file, name)));
            self.copied.extend(others.map(|name| (import, name, place)));
            at = next;
        }
        None
    }

    /// Whether this is a `sys.path.insert(0, folder)`, whose folder was known before the program.
    fn adds_folder(&self, value: ExprId) -> bool {
        let Expr::Method { args, .. } = self.tree[value] else { return false };
        let Expr::Name(list) = self.tree[self.tree.args[args.range()][0].value] else { return false };
        self.tree.symbols.name(list).trim_end() == "_folders"
    }

    /// Whether a value is the same whenever it is computed, and nothing else happens then, as
    /// long as nobody sets the variables that it uses.
    fn is_quiet(&self, value: ExprId, used: &mut Vec<Sym>) -> bool {
        match self.tree[value] {
            Expr::Int(_) | Expr::Float(_) | Expr::Bool(_) | Expr::NoneValue | Expr::Str(_) | Expr::Bytes(_) => true,
            Expr::Name(name) => {
                used.push(name);
                true
            }
            Expr::List(items) | Expr::Dict(items) | Expr::Set(items) | Expr::Tuple(items) => {
                self.tree.items[items.range()].iter().all(|&item| self.is_quiet(item, used))
            }
            Expr::Unary(UnaryOp::Neg, value) => matches!(self.tree[value], Expr::Int(_) | Expr::Float(_)),
            _ => false,
        }
    }
}

#[cold]
fn too_early(import: Span, what: Span) -> Box<Diagnostic> {
    let problem = Diagnostic::unsupported("running a file of your own inside other code is", import);
    let problem = problem.also(what, "this would run too early");
    Box::new(problem.help("import it at the start of the file, so that it runs once and first"))
}
