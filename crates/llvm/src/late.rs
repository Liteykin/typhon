//! Loops that stop the program a little later.
//!
//! A division has to test whether it divides by zero, and an `assert` whether it holds. If not, the
//! program stops there, so LLVM can't run several rounds at once, or keep in registers what a loop
//! writes to memory. But the program never reads that memory again. So if a loop only calculates
//! and writes numbers, and has a single place where it can stop, it notes the failure instead and
//! runs to its end. A single test after it then stops the program with the same message. That is
//! never later than the loop would have ended anyway.
//!
//! What comes after the test in the loop then runs with numbers that the test should have excluded.
//! So nothing there may rely on them, and the test has to be about floats: what is known about them
//! never proves anything about an index.

use crate::function::Translator;
use crate::module::RUNTIME;
use crate::trial::{is_harmless, way_out};
use std::fmt::Write;
use typhon_ir::{Binary, Block, Exits, Function, Op, Type, Unary, Val};

/// One of these loops, with everything inside of it.
pub struct Late {
    pub header: Block,
    end: Block,
    /// The block with the only jump out of the loop, and the block that it leads to.
    last: Block,
    done: Block,
    check: Val,
}

impl Late {
    pub fn has(&self, block: Block) -> bool {
        (self.header..self.end).contains(&block)
    }
}

/// Finds these loops, without those inside of others. While the program ends, its own methods can
/// still run and look at objects. So if there are hooks, the loop must not write anything.
pub fn late(f: &Function, live: &[bool], exits: &Exits, reached: &[bool], has_hooks: bool) -> Vec<Late> {
    let mut found: Vec<Late> = vec![];
    for l in f.loops.iter().filter(|l| l.counter.is_some() && !l.runs) {
        if found.last().is_some_and(|late| late.has(l.header)) {
            continue;
        }
        let Some((last, done)) = way_out(f, reached, l.header, l.end) else { continue };
        let blocks = (l.header.0..l.end.0).map(Block).filter(|b| reached[b.0 as usize]);
        let mut checks = vec![];
        let can_wait = blocks.flat_map(|b| f.body(b)).filter(|v| live[v.0 as usize]).all(|v| match f.op(v) {
            _ if exits.find(v).is_some() => false,
            Op::Check(test, ..) => {
                checks.push(v);
                is_about_floats(f, test)
            }
            Op::Set(_, _, a) | Op::Put(_, _, a, _) | Op::Store(_, a) => !has_hooks && !f.ty(a).is_ref(),
            Op::Load(_) => true,
            Op::Unary(Unary::Truncate, _) => false,
            op => is_harmless(f, op),
        });
        if let (true, &[check]) = (can_wait, &checks[..]) {
            found.push(Late { header: l.header, end: l.end, last, done, check });
        }
    }
    found
}

fn is_about_floats(f: &Function, test: Val) -> bool {
    match f.op(test) {
        Op::Compare(_, a, _) => f.ty(a) == Type::Float,
        Op::Unary(Unary::Not, a) => is_about_floats(f, a),
        Op::Binary(Binary::And | Binary::Or, a, b) => is_about_floats(f, a) && is_about_floats(f, b),
        _ => false,
    }
}

impl Translator<'_, '_> {
    /// The variables that note a failure. Once one is set, the program always stops.
    pub fn write_late(&self, text: &mut String) {
        for header in self.lates.iter().map(|late| late.header.0) {
            let _ = writeln!(text, "  %failed{header} = alloca i1\n  store i1 false, ptr %failed{header}");
        }
    }

    /// Notes that a check has failed if it belongs to such a loop. Returns whether it does.
    pub fn check_later(&mut self, v: Val, test: Val) -> bool {
        let Some(late) = self.lates.iter().find(|late| late.check == v) else { return false };
        let (header, test) = (late.header.0, self.get(test));
        let wrong = self.value(format_args!("xor i1 {test}, true"));
        let before = self.value(format_args!("load i1, ptr %failed{header}"));
        let after = self.value(format_args!("or i1 {before}, {wrong}"));
        self.line(format_args!("store i1 {after}, ptr %failed{header}"));
        true
    }

    /// The label of the test after such a loop, if this jump leaves one.
    pub fn late_way(&self, from: Block, to: Block) -> Option<String> {
        let late = self.lates.iter().find(|late| (late.last, late.done) == (from, to))?;
        Some(format!("late{}", late.header.0))
    }

    /// Writes the test after the loop, which goes on to the label `to`.
    pub fn stop_late(&mut self, label: &str, to: &str) {
        let late = self.lates.iter().find(|late| label == format!("late{}", late.header.0));
        let (header, check) = late.map(|late| (late.header.0, late.check)).expect("it comes from `late_way`");
        let Op::Check(_, failure, message) = self.f.op(check) else { unreachable!("it was found as one") };
        let site = self.constants.site(self.f, Some(check), Some(failure), message);
        let stop = self.new_label("stop");
        let _ = writeln!(
            self.cold,
            "{label}:\n  %has{header} = load i1, ptr %failed{header}\n  \
             br i1 %has{header}, label %{stop}, label %{to}, !prof !0\n\
             {stop}:\n  call {RUNTIME}void @typhon_stop(ptr {site})\n  unreachable"
        );
    }
}
