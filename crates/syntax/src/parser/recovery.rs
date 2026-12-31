//! How to go on after a mistake, so that one run shows all of them.
//!
//! A statement with a mistake is left out, together with the lines that belong to it. What comes
//! next is the first line that starts a statement of the same block, or of one around it.

use super::*;

/// What is the same before each statement of a block.
#[derive(Clone, Copy)]
pub(super) struct Around {
    depth: u32,
    in_loop: bool,
    in_function: bool,
    in_inner: bool,
    function: Option<u32>,
    no_return: bool,
    no_break: bool,
    only_types: bool,
    told: Option<Told>,
    class: Option<u32>,
    class_name: Option<Sym>,
    scopes: usize,
    sees_scope: bool,
    own_object: Option<nested::OwnObject>,
    renamed: usize,
    bound: usize,
    unbound: usize,
    type_params: usize,
    hidden: usize,
    level: usize,
}

/// How much of everything there was before a statement.
struct Sizes {
    exprs: usize,
    stmts: usize,
    functions: usize,
    classes: usize,
    shared: usize,
    members: usize,
    more_bases: usize,
    bases: usize,
    params: usize,
    args: usize,
    items: usize,
    links: usize,
    guards: usize,
    exits: usize,
    generics: usize,
    given_types: usize,
}

impl<'a> Parser<'a> {
    pub(super) fn around(&mut self) -> Around {
        Around {
            depth: self.depth,
            in_loop: self.in_loop,
            in_function: self.in_function,
            in_inner: self.in_inner,
            function: self.function,
            no_return: self.no_return,
            no_break: self.no_break,
            only_types: self.only_types,
            told: self.told,
            class: self.class,
            class_name: self.class_name,
            scopes: self.scopes.len(),
            sees_scope: self.sees_scope,
            own_object: self.own_object,
            renamed: self.renamed.len(),
            bound: self.bound.len(),
            unbound: self.unbound.len(),
            type_params: self.type_params.len(),
            hidden: self.here().hidden.len(),
            level: self.lexer.level(),
        }
    }

    /// Reads all statements of a block. The lexer is at its first one.
    pub(super) fn statements(&mut self) -> Result<()> {
        let around = self.around();
        while !matches!(self.tok.kind, Kind::Dedent | Kind::End) {
            let from = self.tok.lo;
            let sizes = self.is_partly.then(|| self.sizes());
            let result = if self.depth == 0 { self.outer_statement() } else { self.statement() };
            if let Err(problem) = result {
                self.recover(problem, from, &around)?;
                if let Some(sizes) = sizes {
                    self.cut(&sizes);
                }
            }
        }
        // Lines that something only went past can have a mistake too.
        match &self.lexer.problem {
            Some(problem) if self.lexer.is_after_mistake(self.tok) => Err(problem.clone()),
            _ => Ok(()),
        }
    }

    fn sizes(&self) -> Sizes {
        let tree = &self.tree;
        Sizes {
            exprs: tree.exprs.len(),
            stmts: tree.stmts.len(),
            functions: tree.functions.len(),
            classes: tree.classes.len(),
            shared: tree.shared.len(),
            members: tree.members.len(),
            more_bases: tree.more_bases.len(),
            bases: tree.bases.len(),
            params: tree.params.len(),
            args: tree.args.len(),
            items: tree.items.len(),
            links: tree.links.len(),
            guards: tree.guards.len(),
            exits: self.exits.len(),
            generics: tree.generics.len(),
            given_types: tree.given_types.len(),
        }
    }

    /// Takes everything out of the tree that came later.
    fn cut(&mut self, sizes: &Sizes) {
        let tree = &mut self.tree;
        tree.exprs.truncate(sizes.exprs);
        tree.named.truncate(tree.named.partition_point(|id| id.index() < sizes.exprs));
        tree.recursive.retain(|known| known.1.index() < sizes.exprs);
        tree.same_methods.retain(|same| (same.0 as usize) < sizes.classes);
        tree.set_by_init.retain(|set| (set.0 as usize) < sizes.functions);
        tree.shown.retain(|shown| shown.0.index() < sizes.exprs);
        tree.expr_spans.truncate(sizes.exprs);
        tree.stmts.truncate(sizes.stmts);
        tree.stmt_spans.truncate(sizes.stmts);
        tree.functions.truncate(sizes.functions);
        tree.classes.truncate(sizes.classes);
        tree.shared.truncate(sizes.shared);
        tree.members.truncate(sizes.members);
        tree.more_bases.truncate(sizes.more_bases);
        tree.bases.truncate(sizes.bases);
        tree.params.truncate(sizes.params);
        tree.args.truncate(sizes.args);
        tree.items.truncate(sizes.items);
        tree.links.truncate(sizes.links);
        tree.guards.truncate(sizes.guards);
        tree.generics.truncate(sizes.generics);
        tree.given_types.truncate(sizes.given_types);
        self.exits.truncate(sizes.exits);
    }

    /// Notes a problem with the statement at `from`, and goes on after it. Fails if that can't
    /// be told apart from what comes next.
    #[cold]
    pub(super) fn recover(&mut self, problem: Box<Diagnostic>, from: u32, around: &Around) -> Result<()> {
        if self.needs.is_some() || self.in_library {
            return Err(problem);
        }
        // A token that can't be read explains more than what the parser expected instead.
        let unreadable = self.lexer.is_after_mistake(self.tok).then(|| self.lexer.problem.take()).flatten();
        let (at, ends_file) = match &unreadable {
            // The lexer stops at such a token, so it can't say where it ends.
            Some(problem) => (problem.main.span.lo, self.lexer.is_open_text(problem.main.span.lo)),
            None => (self.tok.lo, false),
        };
        let open = (unreadable.is_none()).then(|| self.lexer.open_before(from, at)).flatten();
        self.note(match open {
            Some(open) => *open,
            None => *unreadable.unwrap_or(problem),
        });

        self.items.clear();
        self.args.clear();
        self.links.clear();
        self.defaults.clear();
        (self.function, self.in_inner) = (around.function, around.in_inner);
        (self.in_type, self.in_header) = (false, false);
        self.leave_aliases();
        if self.class.is_none() {
            self.members = None;
        }
        self.lazy = None;
        (self.depth, self.in_loop, self.in_function) = (around.depth, around.in_loop, around.in_function);
        (self.no_return, self.no_break) = (around.no_return, around.no_break);
        (self.only_types, self.told) = (around.only_types, around.told);
        (self.class, self.class_name) = (around.class, around.class_name);
        self.scopes.truncate(around.scopes);
        (self.sees_scope, self.own_object, self.inside) = (around.sees_scope, around.own_object, None);
        self.unbind(around.bound);
        self.unbound.truncate(around.unbound);
        self.renamed.truncate(around.renamed);
        self.type_params.truncate(around.type_params);
        self.here().hidden.truncate(around.hidden);

        self.lexer.skip_statement(from, at, ends_file, around.level);
        self.refill();
        self.last = self.tok.lo;
        Ok(())
    }

    /// Adds a problem, unless it may only be there because of an earlier one: what a statement
    /// with a mistake defines is missing afterwards.
    pub(super) fn note(&mut self, problem: Diagnostic) {
        // What a name for a type stands for is read more than once.
        let is_known = self.problems.iter().any(|p| p.code == problem.code && p.main.span == problem.main.span);
        if !is_known && (self.problems.is_empty() || problem.code != "E0303") {
            self.problems.push(problem);
        }
    }
}
