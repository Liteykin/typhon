//! One name for several variables. In
//!
//! ```python
//! words = input()
//! words = words.split()
//! ```
//!
//! nothing after the second line can still see the text. So these are two variables, which can
//! have two types. Python has only names, and a type checker sees the one variable that they
//! stand for, so this is for a name that changes its type.

use crate::tree::{Name, StmtId, StmtKind, Tree};
use crate::{Expr, ExprId, Sym};

/// Which of the places that set a variable can be the last one before some point: one bit each.
type Sets = u64;

/// A place that sets a variable, or gives it a type.
struct Place {
    /// `None` for a parameter.
    stmt: Option<StmtId>,
    has_type: bool,
    /// Whether it only gives a type, and leaves the value to the next place.
    is_bare: bool,
}

/// The names that belong to variables of their own, each with the number of its variable.
#[derive(Default, Debug)]
pub struct Lives {
    sym: Sym,
    /// The variables besides the first one, which keeps its name: whether a type before each of
    /// them would count for it too.
    more: Vec<bool>,
    stmts: Vec<(StmtId, usize)>,
    exprs: Vec<(ExprId, usize)>,
}

/// Goes through a function in the order in which it runs.
struct Walk<'t, 'a> {
    tree: &'t Tree<'a>,
    sym: Sym,
    places: Vec<Place>,
    /// Where the variable is read, and what can have set it.
    reads: Vec<(ExprId, Sets)>,
    /// Places that share a variable, whatever reads it.
    same: Vec<Sets>,
    /// What an exception can find, and those that leave a loop or go on with its next round.
    raised: Sets,
    breaks: Sets,
    continues: Sets,
    /// Whether something sets the variable in a way that this doesn't follow.
    is_lost: bool,
}

impl Tree<'_> {
    /// The variables behind one name in a function, or in the code outside of functions. `None`
    /// if there is only one. A type holds until the next one, unless types are still missing.
    pub fn lives(&self, function: Option<u32>, sym: Sym, types_hold: bool) -> Option<Lives> {
        if self.is_shared(function, sym) {
            return None;
        }
        let mut walk = Walk {
            tree: self,
            sym,
            places: vec![],
            reads: vec![],
            same: vec![],
            raised: 0,
            breaks: 0,
            continues: 0,
            is_lost: false,
        };
        let (from, end) = match function {
            Some(function) => self.functions[function as usize].body,
            None => (StmtId(0), StmtId(self.stmts.len() as u32)),
        };
        let is_param = |function: u32| {
            let params = self.functions[function as usize].params;
            self.params[params.range()].iter().any(|param| param.name.sym == sym)
        };
        let mut start = 0;
        if function.is_some_and(is_param) {
            walk.places.push(Place { stmt: None, has_type: true, is_bare: false });
            start = 1;
        }
        walk.block(from, end, start);
        if walk.is_lost || !walk.saw_all(function) { None } else { walk.found(types_hold) }
    }

    /// Whether code in other functions can see the variable.
    fn is_shared(&self, function: Option<u32>, sym: Sym) -> bool {
        let is_in = |list: crate::List| self.taken[list.range()].iter().any(|taken| taken.name.sym == sym);
        let mut inner = self.functions.iter().filter_map(|f| f.inner).filter(|inner| inner.outer == function);
        let is_outer = |stmt: &crate::Stmt| match stmt.kind {
            StmtKind::Global(name) | StmtKind::Nonlocal(name) => name.sym == sym,
            _ => false,
        };
        let own = function.map_or((StmtId(0), StmtId(self.stmts.len() as u32)), |f| self.functions[f as usize].body);
        let has_it = |stmts: (StmtId, StmtId)| {
            let all = &self.stmts[stmts.0.0 as usize..stmts.1.0 as usize];
            all.iter().filter_map(|stmt| stmt.kind.sets()).any(|(name, _)| name.sym == sym)
        };
        let reads_it = |f: &crate::Function| {
            let is_own = self.params[f.params.range()].iter().any(|param| param.name.sym == sym) || has_it(f.body);
            let exprs = &self.exprs[f.exprs.0 as usize..f.exprs.1 as usize];
            !is_own && exprs.iter().any(|expr| expr.reads() == Some(sym))
        };
        inner.any(|inner| is_in(inner.taken))
            || self.stmts[own.0.0 as usize..own.1.0 as usize].iter().any(is_outer)
            || function.is_none() && self.functions.iter().any(reads_it)
    }

    /// The variable that has the name of this one in Python. Several can have the same.
    pub fn first_life(&self, sym: Sym) -> Sym {
        self.split.binary_search_by_key(&sym.0, |split| split.0.0).map_or(sym, |at| self.split[at].1)
    }

    /// Gives each variable behind a name a name of its own that looks the same.
    pub fn rename(&mut self, lives: &Lives) {
        let text = self.symbols.name(lives.sym);
        let names: Vec<Sym> = lives.more.iter().map(|_| self.symbols.fresh(text)).collect();
        let after_type = names.iter().zip(&lives.more).filter(|&(_, &is_after)| is_after);
        self.after_type.extend(after_type.map(|(&name, _)| name));
        let first = self.first_life(lives.sym);
        self.split.extend(names.iter().map(|&name| (name, first)));
        for &(stmt, number) in &lives.stmts {
            let (StmtKind::Assign { target, .. }
            | StmtKind::AssignSame { target, .. }
            | StmtKind::Declare { target, .. }
            | StmtKind::Update { target, .. }
            | StmtKind::For { target, .. }) = &mut self.stmts[stmt.0 as usize].kind
            else {
                unreachable!("nothing else is followed")
            };
            target.sym = names[number - 1];
        }
        for &(id, number) in &lives.exprs {
            let (Expr::Name(name) | Expr::Call { callee: name, .. }) = &mut self.exprs[id.index()] else {
                unreachable!("nothing else reads a variable")
            };
            *name = names[number - 1];
        }
    }
}

impl Lives {
    /// Whether a statement sets another variable than the first one.
    pub fn starts_another(&self, stmt: StmtId) -> bool {
        self.stmts.iter().any(|&(other, _)| other == stmt)
    }
}

impl Walk<'_, '_> {
    /// Goes through some statements after each other, and returns what can be the last place
    /// after them. That is nothing if they never get to their end.
    fn block(&mut self, from: StmtId, end: StmtId, mut now: Sets) -> Sets {
        for stmt in self.tree.block(from, end) {
            now = self.stmt(stmt, now);
        }
        now
    }

    fn stmt(&mut self, at: StmtId, now: Sets) -> Sets {
        let (kind, end, body) = (self.tree[at].kind, self.tree[at].end, StmtId(at.0 + 1));
        match kind {
            StmtKind::Assign { target, value } | StmtKind::AssignSame { target, value } => {
                self.read(value, now);
                self.set(at, target, now)
            }
            StmtKind::Declare { target, value, .. } => {
                self.read_all(&[value], now);
                let after = self.set(at, target, now);
                if value.is_some() { after } else { now }
            }
            StmtKind::Update { target, value, .. } => {
                self.read(value, now);
                let after = self.set(at, target, now);
                if target.sym == self.sym {
                    // It has one name for what it reads and what it sets.
                    self.same.push(now | after);
                }
                after
            }
            StmtKind::Together { value } => {
                self.read_all(&[value], now);
                let inside: Vec<StmtId> = self.tree.block(body, end).collect();
                // The values come before all targets.
                inside.iter().fold(now, |after, &stmt| match self.tree[stmt].kind {
                    StmtKind::Assign { target, value } | StmtKind::AssignSame { target, value } => {
                        self.read(value, now);
                        self.set(stmt, target, after)
                    }
                    _ => {
                        self.stmt(stmt, now | after);
                        after
                    }
                })
            }
            StmtKind::Put { place, value } | StmtKind::PutSame { place, value } => {
                self.read_all(&[Some(place), Some(value)], now)
            }
            StmtKind::PutTyped { place, value, .. } => self.read_all(&[Some(place), value], now),
            StmtKind::Change { place, value, .. } => self.read_all(&[Some(place), Some(value)], now),
            StmtKind::Leave { left, raised, .. } => self.read_all(&[Some(left), Some(raised)], now),
            StmtKind::Assert { test, message } => self.read_all(&[Some(test), message], now),
            StmtKind::Delete(value) | StmtKind::Yield(value) | StmtKind::Expr(value) => {
                self.read_all(&[Some(value)], now)
            }
            StmtKind::Raise { value, cause } => {
                self.read_all(&[value, cause], now);
                0
            }
            StmtKind::Return(value) => {
                self.read_all(&[value], now);
                0
            }
            StmtKind::Break => {
                self.breaks |= now;
                0
            }
            StmtKind::Continue => {
                self.continues |= now;
                0
            }
            StmtKind::Named { target, .. } | StmtKind::Forget(target) => {
                self.is_lost |= target.sym == self.sym;
                now
            }
            StmtKind::If { test, other } => {
                self.read(test, now);
                self.block(body, other, now) | self.block(other, end, now)
            }
            StmtKind::While { test, other, .. } => {
                let after = self.rounds(now, |walk, now| {
                    walk.read(test, now);
                    walk.block(body, other, now)
                });
                let is_endless = self.tree.literal_truth(test) == Some(true);
                let after = (if is_endless { 0 } else { after.0 }, after.1);
                self.block(other, end, after.0) | after.1
            }
            StmtKind::For { target, items, other } => {
                self.read(items, now);
                let (after, breaks) = self.rounds(now, |walk, now| {
                    let now = walk.set(at, target, now);
                    walk.block(body, other, now)
                });
                self.block(other, end, after) | breaks
            }
            StmtKind::Try { handlers, other, last } => self.stmt_try(at, [handlers, other, last], now),
            // Only a `try` has these inside.
            StmtKind::Except { .. } => unreachable!("the `try` goes through it"),
            StmtKind::Def(_) | StmtKind::Class(_) => now,
            StmtKind::Global(_) | StmtKind::Nonlocal(_) | StmtKind::Pass => now,
        }
    }

    /// Goes through the body of a loop until another round finds nothing else. Returns what is
    /// last when the loop is done, and when a `break` leaves it.
    fn rounds(&mut self, now: Sets, mut body: impl FnMut(&mut Self, Sets) -> Sets) -> (Sets, Sets) {
        let around = (std::mem::take(&mut self.breaks), std::mem::take(&mut self.continues));
        let mut head = now;
        loop {
            let next = head | body(self, head) | self.continues;
            if next == head {
                break;
            }
            head = next;
        }
        let breaks = std::mem::replace(&mut self.breaks, around.0);
        self.continues = around.1;
        (head, breaks)
    }

    fn stmt_try(&mut self, at: StmtId, [handlers, other, last]: [StmtId; 3], now: Sets) -> Sets {
        let end = self.tree[at].end;
        let around = std::mem::replace(&mut self.raised, now);
        let jumps = (std::mem::take(&mut self.breaks), std::mem::take(&mut self.continues));
        let done = self.block(StmtId(at.0 + 1), handlers, now);
        let caught = self.raised;
        let mut after = self.block(other, last, done);
        for handler in self.tree.block(handlers, other) {
            if let StmtKind::Except { classes, .. } = self.tree[handler].kind {
                self.read_all(&[classes], caught);
            }
            after |= self.block(StmtId(handler.0 + 1), self.tree[handler].end, caught);
        }
        if last < end {
            // It runs after an exception too, and before each jump out of here.
            let left = self.block(last, end, self.raised);
            let ends_it = |stmt: StmtId| matches!(self.tree[stmt].kind, StmtKind::Leave { .. });
            let is_ended = self.tree.block(last, end).any(ends_it);
            for jump in [&mut self.breaks, &mut self.continues] {
                *jump = if *jump == 0 { 0 } else { *jump | left };
            }
            after = if after == 0 { 0 } else { self.block(last, end, after) };
            after |= if is_ended { left } else { 0 };
        }
        self.raised |= around;
        self.breaks |= jumps.0;
        self.continues |= jumps.1;
        after
    }

    fn read_all(&mut self, values: &[Option<ExprId>], now: Sets) -> Sets {
        values.iter().flatten().for_each(|&value| self.read(value, now));
        now
    }

    /// Notes where an expression reads the variable.
    fn read(&mut self, value: ExprId, now: Sets) {
        let mut index = self.tree.first_of(value);
        while index <= value.index() {
            match self.tree.exprs[index] {
                expr if expr.reads() == Some(self.sym) => self.reads.push((ExprId::new(index), now)),
                Expr::Skip(to) => index = to.index(),
                Expr::Each { target, .. } | Expr::Bind { target, .. } => self.is_lost |= target.sym == self.sym,
                _ => {}
            }
            index += 1;
        }
    }

    /// What is last after a statement that can set the variable.
    fn set(&mut self, at: StmtId, target: Name, now: Sets) -> Sets {
        if target.sym != self.sym {
            return now;
        }
        let known = self.places.iter().position(|place| place.stmt == Some(at));
        let number = known.unwrap_or_else(|| {
            let kind = self.tree[at].kind;
            let has_type = matches!(kind, StmtKind::Declare { .. });
            let is_bare = matches!(kind, StmtKind::Declare { value: None, .. });
            self.places.push(Place { stmt: Some(at), has_type, is_bare });
            self.places.len() - 1
        });
        if number >= Sets::BITS as usize {
            self.is_lost = true;
            return now;
        }
        self.raised |= 1 << number;
        1 << number
    }

    /// Whether this found every place that reads the variable.
    fn saw_all(&self, function: Option<u32>) -> bool {
        let tree = self.tree;
        let ranges = |f: &crate::Function| f.exprs.0 as usize..f.exprs.1 as usize;
        let own = function.map_or(0..tree.exprs.len(), |function| ranges(&tree.functions[function as usize]));
        let is_inside = |index: usize| {
            let mut others = tree.functions.iter().enumerate().filter(|&(f, _)| Some(f as u32) != function);
            others.any(|(_, f)| own.contains(&(f.exprs.0 as usize)) && ranges(f).contains(&index))
        };
        let is_it = |index: &usize| tree.exprs[*index].reads() == Some(self.sym);
        let is_seen = |index: usize| self.reads.iter().any(|read| read.0.index() == index);
        own.clone().filter(is_it).all(|index| is_seen(index) || is_inside(index))
    }

    /// Puts the places together that something reads together.
    fn found(self, types_hold: bool) -> Option<Lives> {
        let mut first: Vec<usize> = (0..self.places.len()).collect();
        let mut join = |sets: Sets| {
            let mut all = (0..first.len()).filter(|&number| sets & (1 << number) != 0);
            let Some(one) = all.next() else { return };
            for other in all.collect::<Vec<_>>() {
                let (a, b) = (first[one].min(first[other]), first[one].max(first[other]));
                first.iter_mut().filter(|number| **number == b).for_each(|number| *number = a);
            }
        };
        self.reads.iter().map(|read| read.1).chain(self.same.iter().copied()).for_each(&mut join);
        let mut in_order: Vec<usize> = (0..self.places.len()).collect();
        in_order.sort_by_key(|&number| self.places[number].stmt.map(|stmt| stmt.0));
        for next in in_order.windows(2) {
            if self.places[next[0]].is_bare && !self.places[next[1]].has_type {
                join(1 << next[0] | 1 << next[1]);
            }
        }
        let mut typed = None;
        for &number in in_order.iter().filter(|_| types_hold) {
            match typed {
                _ if self.places[number].has_type => typed = Some(number),
                Some(typed) => join(1 << typed | 1 << number),
                None => {}
            }
        }
        let mut kinds = first.clone();
        kinds.sort_unstable();
        kinds.dedup();
        let number = |place: usize| kinds.iter().position(|&kind| kind == first[place]).expect("it is one of them");
        let stmts = self.places.iter().enumerate().filter_map(|(place, at)| Some((at.stmt?, number(place))));
        let exprs = self.reads.iter().filter(|read| read.1 != 0);
        let exprs = exprs.map(|read| (read.0, number(read.1.trailing_zeros() as usize)));
        // Whether something with a type comes before the first place of a variable.
        let is_after = |kind: &usize| {
            let before = in_order.iter().take_while(|&&place| first[place] != *kind);
            before.into_iter().any(|&place| self.places[place].has_type)
        };
        let lives = Lives {
            sym: self.sym,
            more: kinds.iter().skip(1).map(is_after).collect(),
            stmts: stmts.filter(|stmt| stmt.1 > 0).collect(),
            exprs: exprs.filter(|expr| expr.1 > 0).collect(),
        };
        (!lives.more.is_empty()).then_some(lives)
    }
}
