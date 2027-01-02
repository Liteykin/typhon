//! Translates one function from the IR to LLVM's.
//!
//! LLVM knows best how to add two numbers and test for overflow. What it can't know is what the
//! compiler has proven, so that is what this module passes on.

use crate::chosen::chosen;
use crate::growing::{Growing, Known, growing};
use crate::here::{Here, here};
use crate::index::Index;
use crate::known::{self, Made, made};
use crate::late::{Late, late};
use crate::module::{Constants, OWN, PERSONALITY, RUNTIME, name};
use crate::parts::{Private, private_lists};
use crate::sums::{Sum, sums};
use crate::trial::{MOST_ADDS, Trial, reached, trials};
use std::fmt::Write;
use typhon_ir::RESULT;
use typhon_ir::layout::MOST_TAKEN;
use typhon_ir::{Binary, Block, End, Exits, Failure, Function, List, Loop, Op, Order, Range, Ranges, Routine};
use typhon_ir::{Part, START, Slot, Type, Unary, Val, layout, place};
use typhon_runtime::{EXTRA, FAILED, LARGE, STACK_BIT, TAKEN};

/// Ints up to here are exact as floats.
const EXACT: i64 = 1 << 53;

/// Marks branches that are never taken in a program without errors.
const NEVER: &str = "!prof !0";
const ALMOST_ALWAYS: &str = "!prof !1";

#[derive(Clone, Copy)]
pub enum Version<'t> {
    Fast { ranges: &'t Ranges, exits: &'t Exits },
    Wide,
}

/// Whether programs test what the compiler has proven about them, to find mistakes of the compiler.
pub fn doubts() -> bool {
    cfg!(debug_assertions) && std::env::var_os("TYPHON_DOUBTS").is_some()
}

pub struct Translator<'t, 'p> {
    pub program: &'t typhon_lower::Program<'p, 'p>,
    function: u32,
    pub f: &'t Function,
    version: Version<'t>,
    pub now: Val,
    pub constants: &'t mut Constants<'p>,
    /// Which operations are needed.
    live: Vec<bool>,
    /// See [`Function::tested`].
    tested: Vec<bool>,
    /// The code after the parameters of each block, and the label where it ends.
    blocks: Code,
    pub out: String,
    /// The label of the code that is being written.
    pub label: String,
    /// Code for errors, away from the rest.
    pub cold: String,
    names: u32,
    /// The number of this copy of the function and what it knows, see [`crate::known`].
    pub known: Option<(usize, known::Known)>,
    /// The lists that it makes and reads itself, see [`crate::known`].
    pub made: Vec<Made>,
    /// The lists whose items are in the frame of the function, see [`crate::here`].
    pub here: Vec<Here>,
    /// The texts that a loop makes longer, see [`crate::growing`].
    pub growing: Growing,
    /// What is known about these texts where they enter the loop, by the block of the jump.
    pub entered: Vec<(Block, Val, Known)>,
    /// The lists whose parts are variables, see [`crate::parts`], and those that are private at
    /// this point.
    pub private: Vec<Private>,
    pub only_ours: Vec<Val>,
    /// The indexes in this block that need only one test, see [`crate::index`], and those that were
    /// tested before: the place, the index, the length, and the block of the test.
    pub indexes: Vec<Index>,
    pub checked: Vec<(Val, Val, Val, Block)>,
    /// The blocks that stay apart from others, see [`crate::chosen`].
    chosen: Vec<Block>,
    /// The loops that are nothing but a sum, see [`crate::sums`].
    pub sums: Vec<Sum>,
    /// The loops that only stop the program after their end, see [`crate::late`].
    pub lates: Vec<Late>,
    /// The loops that get a copy without checks, and the one whose copy is being written.
    trials: Vec<Trial>,
    pub trial: Option<usize>,
}

type Code = Vec<(String, String)>;

impl<'t, 'p> Translator<'t, 'p> {
    pub fn new(
        program: &'t typhon_lower::Program<'p, 'p>,
        function: u32,
        f: &'t Function,
        version: Version<'t>,
        constants: &'t mut Constants<'p>,
    ) -> Self {
        let live = match version {
            Version::Fast { exits, .. } => exits.live.clone(),
            Version::Wide => typhon_ir::live(f),
        };
        let (mut sums, mut trials, mut lates) = match version {
            Version::Fast { exits, .. } => {
                let (reached, has_hooks) = (reached(f), !program.hooks.is_empty());
                let trials = trials(f, &live, exits, &reached);
                (sums(f, &live, exits), trials, late(f, &live, exits, &reached, has_hooks))
            }
            Version::Wide => Default::default(),
        };
        trials.retain(|trial| !lates.iter().any(|late| late.has(trial.header)));
        lates.retain(|late| !trials.iter().any(|trial| trial.has(late.header)));
        trials.retain(|trial| sums.iter().all(|sum| sum.header != trial.header));
        let growing = match version {
            Version::Fast { .. } => growing(f, &live, &trials),
            Version::Wide => Growing::default(),
        };
        // A sum can't pass on the size and the room of a growing text.
        sums.retain(|sum| f.params(sum.done).all(|p| !growing.has(p)));
        let tested = f.tested(&live);
        let mut private = match version {
            Version::Fast { .. } => private_lists(f, &live, &tested, program.layouts()),
            Version::Wide => vec![],
        };
        let here = match version {
            Version::Fast { .. } => here(f, &live, program.layouts()),
            Version::Wide => vec![],
        };
        private.retain(|private| here.iter().all(|here| here.list != private.list));
        let mut made = match version {
            Version::Fast { .. } => made(program, &constants.lists, f, &live),
            Version::Wide => vec![],
        };
        made.retain(|made| here.iter().all(|here| here.list != made.list));
        let (out, label, cold) = Default::default();
        Translator {
            program,
            function,
            f,
            version,
            now: Val(0),
            constants,
            tested,
            live,
            blocks: vec![],
            out,
            label,
            cold,
            names: 0,
            known: None,
            made,
            here,
            growing,
            entered: vec![],
            private,
            only_ours: vec![],
            indexes: vec![],
            checked: vec![],
            chosen: chosen(f),
            sums,
            lates,
            trials,
            trial: None,
        }
    }

    pub fn run(mut self, text: &mut String) {
        let f = self.f;
        let entry = Block(0);
        let reached = reached(f);
        for block in f.all_blocks() {
            let code = if reached[block.0 as usize] { self.block(block) } else { Default::default() };
            self.blocks.push(code);
        }
        let before_sums: Vec<String> = (0..self.sums.len()).map(|index| self.write_sum(index)).collect();
        let copies: Vec<Code> = (0..self.trials.len()).map(|index| self.copy(index)).collect();
        let mut params: Vec<String> = f.params(entry).map(|v| format!("{} %v{}", name(f.ty(v)), v.0)).collect();
        params.extend(self.known_params());
        let returns = f.returns.map_or("void", name);
        let _ = writeln!(
            text,
            "; {}\ndefine internal {OWN} {returns} @{}{}({}) {} personality ptr @{PERSONALITY} {{",
            f.name,
            if self.is_wide() {
                "w"
            } else if self.known.is_some() {
                "k"
            } else {
                "f"
            },
            self.known.as_ref().map_or(self.function, |known| known.0 as u32),
            params.join(", "),
            // A wide version rarely runs, so it is never inlined.
            if self.is_wide() { "cold noinline #0" } else { "#0" },
        );
        let edges_of = self.edges(&reached);
        for block in f.all_blocks().filter(|block| reached[block.0 as usize]) {
            let _ = writeln!(text, "b{}:", block.0);
            if block == entry {
                self.trials.iter().for_each(|t| _ = writeln!(text, "  %notes{} = alloca i64", t.header.0));
                self.write_known(text);
                self.write_here(text);
                self.write_late(text);
                self.write_variables(text);
            }
            for (index, param) in f.params(block).enumerate().filter(|_| block != entry) {
                if !self.live[param.0 as usize] {
                    continue;
                }
                // Only a trial that failed leads to such a loop from outside.
                let trial = self.trials.iter().find(|t| t.header == block);
                // The same goes for sums.
                let sum = self.sum_at(block);
                let is_way_in = |from: Block| trial.is_none_or(|t| t.has(from)) && sum.is_none_or(|_| from == block);
                let edges = edges_of[block.0 as usize].iter().filter(|e| is_way_in(e.2));
                let mut from: Vec<_> =
                    edges.map(|(from, args, _)| (self.get(f.list(*args)[index]), from.clone())).collect();
                if trial.is_some() {
                    from.push((format!("%in{}", param.0), format!("tried{}", block.0)));
                }
                from.extend(sum.into_iter().flat_map(|sum| self.ways_into_sum(sum, param)));
                from.extend(self.sums.iter().filter(|s| s.done == block).map(|sum| self.after_sum(sum, index)));
                for trial in self.trials.iter().filter(|t| t.done == block) {
                    let to =
                        f.block(trial.last).end.targets().find(|to| to.block == block).expect("this is its way out");
                    from.push((
                        self.copied(trial, &self.get(f.list(to.args)[index])),
                        format!("tried{}", trial.header.0),
                    ));
                }
                self.phi(text, &format!("%v{}", param.0), param, &from);
                if self.is_growing(param) {
                    let from = edges_of[block.0 as usize].iter();
                    let from: Vec<_> =
                        from.map(|(label, args, from)| (*from, f.list(*args)[index], label.clone())).collect();
                    self.more_phis(text, param, &from);
                }
            }
            *text += &self.blocks[block.0 as usize].0;
        }
        for (sum, code) in self.sums.iter().zip(&before_sums) {
            let _ = writeln!(text, "sum{}:", sum.header.0);
            self.write_ways_in(text, sum.header, |from| from == sum.header, &edges_of[sum.header.0 as usize]);
            *text += code;
        }
        for (trial, copy) in self.trials.iter().zip(&copies) {
            self.write_trial(text, trial, copy, &edges_of[trial.header.0 as usize]);
        }
        *text += &self.cold;
        *text += "}\n\n";
    }

    /// The code of a block without its parameters, and the label where it ends.
    fn block(&mut self, block: Block) -> (String, String) {
        self.label = format!("b{}", block.0);
        if block == Block(0) && self.program.recursive[self.function as usize] {
            self.test_stack();
        }
        if self.f.loops.iter().any(|l| l.runs && l.header == block) {
            // The assembly is empty, but LLVM must run it in every round.
            self.line(format_args!(
                "call void asm sideeffect \"\", \"\"() nounwind memory(inaccessiblemem: readwrite)"
            ));
        }
        if self.chosen.contains(&block) {
            // It does nothing either, but LLVM can't do it before it knows that this block runs.
            self.line(format_args!(
                "call void asm sideeffect \"\", \"\"() nounwind willreturn memory(inaccessiblemem: readwrite)"
            ));
        }
        self.enter_lists(block);
        let body: Vec<Val> = self.f.body(block).filter(|v| self.live[v.0 as usize]).collect();
        self.find_indexes(&body);
        // Where checks come late, the numbers can be wrong until then.
        let is_late = self.trial.is_some() || self.lates.iter().any(|late| late.has(block));
        let doubts = !is_late && doubts();
        if doubts {
            let params: Vec<Val> = self.f.params(block).filter(|v| self.live[v.0 as usize]).collect();
            params.into_iter().for_each(|v| self.doubt(v));
        }
        for v in body {
            self.write_lengths_for(v);
            let before = self.out.len();
            self.op(v);
            // After an exception, the value has no meaning.
            if doubts && !self.tested[v.0 as usize] && self.out[before..].contains(&format!("  %v{} = ", v.0)) {
                self.doubt(v);
            }
            self.follow_lists(v);
        }
        if self.trial.is_none() {
            self.fill_made(block);
        }
        self.write_lengths_after(block);
        self.enter(block);
        self.end(block);
        (std::mem::take(&mut self.out), std::mem::take(&mut self.label))
    }

    /// Tests the proven range of a value, which can only fail if the compiler has a mistake.
    fn doubt(&mut self, v: Val) {
        let Version::Fast { ranges, .. } = self.version else { return };
        let (range, x) = (ranges.anywhere(v), self.get(v));
        let which = format!("i64 {}, i64 {}", self.function, v.0);
        if range == Range::ALL {
            return;
        }
        let number = match self.f.ty(v) {
            Type::Int => x,
            Type::Bool => self.value(format_args!("zext i1 {x} to i64")),
            Type::Ref(_) => self.value(format_args!("ptrtoint ptr {x} to i64")),
            Type::Float => {
                let is_number = range.is_number();
                self.line(format_args!(
                    "call void @doubt_float(double {x}, i64 {}, i64 {}, {which}, i1 {is_number})",
                    range.lo, range.hi
                ));
                return;
            }
            _ => return,
        };
        self.line(format_args!("call void @doubt(i64 {number}, i64 {}, i64 {}, {which})", range.lo, range.hi));
    }

    fn phi(&self, text: &mut String, name: &str, param: Val, from: &[(String, String)]) {
        let from: Vec<String> = from.iter().map(|(value, from)| format!("[ {value}, %{from} ]")).collect();
        let _ = writeln!(text, "  {name} = phi {} {}", crate::module::name(self.f.ty(param)), from.join(", "));
    }

    /// The jumps that lead to each block: the label that each comes from, its arguments, and its
    /// block.
    fn edges(&self, reached: &[bool]) -> Vec<Vec<(String, List, Block)>> {
        let mut edges = vec![vec![]; self.f.blocks.len()];
        for block in self.f.all_blocks().filter(|block| reached[block.0 as usize]) {
            let mut label = self.blocks[block.0 as usize].1.clone();
            let same = has_one_target(self.f.block(block).end);
            for target in self.f.block(block).end.targets() {
                label = self.late_way(block, target.block).unwrap_or(label);
                edges[target.block.0 as usize].push((label, target.args, block));
                label = if same { format!("side{}", block.0) } else { self.blocks[block.0 as usize].1.clone() };
            }
        }
        edges
    }

    /// Translates a loop again, without its checks.
    fn copy(&mut self, index: usize) -> Code {
        self.trial = Some(index);
        let blocks = self.trials[index].header.0..self.trials[index].end.0;
        let code = blocks.map(|block| self.block(Block(block))).collect();
        self.trial = None;
        code
    }

    /// The code of a copy, where all values of the loop have names of their own.
    fn copied(&self, trial: &Trial, code: &str) -> String {
        let end = self.f.blocks.get(trial.end.0 as usize).map_or(self.f.ops.len() as u32, |b| b.first);
        let ours = self.f.block(trial.header).first..end;
        let mut out = String::with_capacity(code.len() + code.len() / 8);
        let mut parts = code.split("%v");
        out += parts.next().unwrap_or("");
        for part in parts {
            let digits = part.find(|c: char| !c.is_ascii_digit()).unwrap_or(part.len());
            let is_ours = part[..digits].parse().is_ok_and(|n: u32| ours.contains(&n));
            let _ = write!(out, "%v{}{}{}", &part[..digits], if is_ours { "x" } else { "" }, &part[digits..]);
        }
        out
    }

    /// The values that enter a loop from outside, for the code in front of it.
    fn write_ways_in(
        &self,
        text: &mut String,
        header: Block,
        is_inside: impl Fn(Block) -> bool,
        edges: &[(String, List, Block)],
    ) {
        for (index, param) in self.f.params(header).enumerate().filter(|(_, p)| self.live[p.0 as usize]) {
            let outside = edges.iter().filter(|(_, _, block)| !is_inside(*block));
            let value = |args: List| self.get(self.f.list(args)[index]);
            let from: Vec<_> = outside.map(|(from, args, _)| (value(*args), from.clone())).collect();
            self.phi(text, &format!("%in{}", param.0), param, &from);
        }
    }

    /// The copy of a loop, with the code before and after it.
    fn write_trial(&self, text: &mut String, trial: &Trial, copy: &Code, edges: &[(String, List, Block)]) {
        let (f, header) = (self.f, trial.header.0);
        let _ = writeln!(text, "try{header}:");
        self.write_ways_in(text, trial.header, |block| trial.has(block), edges);
        let _ = writeln!(text, "  store i64 0, ptr %notes{header}");
        if !trial.adds.is_empty() {
            // If each number has room for this many additions, then the sum fits.
            let (low, high) = (self.get(trial.counter.low), self.get(trial.counter.high));
            let spare = MOST_ADDS.ilog2() + 2;
            let _ = writeln!(
                text,
                "  %d{header} = sub i64 {high}, {low}\n  \
                 %n{header} = call i64 @llvm.abs.i64(i64 %d{header}, i1 false)\n  \
                 %z{header} = call i64 @llvm.ctlz.i64(i64 %n{header}, i1 false)\n  \
                 %p{header} = sub i64 %z{header}, {spare}\n  \
                 %room{header} = shl i64 1, %p{header}"
            );
        }
        let _ = writeln!(text, "  br label %b{header}x");

        // The jumps inside of the copy are the same as in the original.
        let label = |block: Block| {
            let label = &copy[(block.0 - header) as usize].1;
            if *label == format!("b{}", block.0) { format!("{label}x") } else { label.clone() }
        };
        for (index, (code, _)) in copy.iter().enumerate() {
            let block = Block(header + index as u32);
            let _ = writeln!(text, "b{}x:", block.0);
            for (index, param) in f.params(block).enumerate().filter(|(_, p)| self.live[p.0 as usize]) {
                let mut from = vec![];
                for source in (header..trial.end.0).map(Block) {
                    for to in f.block(source).end.targets().filter(|to| to.block == block) {
                        from.push((self.copied(trial, &self.get(f.list(to.args)[index])), label(source)));
                    }
                }
                if block == trial.header {
                    from.push((format!("%in{}", param.0), format!("try{header}")));
                }
                self.phi(text, &format!("%v{}x", param.0), param, &from);
            }
            *text += &self.copied(trial, code);
        }

        let _ = writeln!(text, "tried{header}:\n  %a{header} = load i64, ptr %notes{header}");
        let mut test = format!("%a{header}");
        if !trial.adds.is_empty() {
            let _ =
                writeln!(text, "  %q{header} = add i64 %p{header}, 1\n  %b{header}n = lshr i64 %a{header}, %q{header}");
            test = format!("%b{header}n");
            for sum in &trial.sums {
                // The sum before the loop must leave room, too.
                let (n, room) = (sum.0, 1u64 << 62);
                let _ = writeln!(
                    text,
                    "  %s{n} = add i64 %in{n}, {room}\n  %h{n} = lshr i64 %s{n}, 63\n  %o{n} = or i64 {test}, %h{n}"
                );
                test = format!("%o{n}");
            }
        }
        let done = trial.done.0;
        let _ = writeln!(
            text,
            "  %ok{header} = icmp eq i64 {test}, 0\n  \
             br i1 %ok{header}, label %b{done}, label %b{header}, {ALMOST_ALWAYS}"
        );
    }

    /// In the copy of a loop: notes that a check would have failed, instead of stopping.
    fn only_note(&mut self, v: Val) -> bool {
        let Some(trial) = self.trial.map(|index| &self.trials[index]) else { return false };
        let (header, added) = (trial.header.0, trial.adds.iter().find(|add| add.0 == v).map(|add| add.1));
        let note = match (self.f.op(v), added) {
            (Op::Binary(op, a, b), Some(added)) => {
                let word = if op == Binary::CheckedSub { "sub" } else { "add" };
                let (x, y, added) = (self.get(a), self.get(b), self.get(added));
                self.line(format_args!("%v{} = {word} i64 {x}, {y}", v.0));
                // The result has no higher bits if the number is in the right range.
                self.value(format_args!("add i64 {added}, %room{header}"))
            }
            (Op::Check(test, ..), _) => {
                let test = self.get(test);
                let wrong = self.value(format_args!("xor i1 {test}, true"));
                self.value(format_args!("zext i1 {wrong} to i64"))
            }
            _ => return false,
        };
        let before = self.value(format_args!("load i64, ptr %notes{header}"));
        let after = self.value(format_args!("or i64 {before}, {note}"));
        self.line(format_args!("store i64 {after}, ptr %notes{header}"));
        true
    }

    /// The label for a jump.
    fn way(&mut self, from: Block, to: Block) -> String {
        let way = self.way_to(from, to);
        let Some(late) = self.late_way(from, to) else { return way };
        self.stop_late(&late, &way);
        late
    }

    fn way_to(&self, from: Block, to: Block) -> String {
        let trial = self.trial.map(|index| &self.trials[index]);
        match (trial, self.trials.iter().find(|t| t.header == to && !t.has(from))) {
            (Some(trial), _) if trial.has(to) => format!("b{}x", to.0),
            (Some(trial), _) => format!("tried{}", trial.header.0),
            (None, Some(trial)) => format!("try{}", trial.header.0),
            (None, None) if from != to && self.sum_at(to).is_some() => format!("sum{}", to.0),
            (None, None) => format!("b{}", to.0),
        }
    }

    /// A value, as it is written where it is used.
    pub fn get(&self, v: Val) -> String {
        match self.f.op(v) {
            Op::Int(value) => value.to_string(),
            Op::Float(value) => float(value),
            Op::Bool(value) => value.to_string(),
            Op::Null => "null".into(),
            _ => format!("%v{}", v.0),
        }
    }

    pub fn is_wide(&self) -> bool {
        matches!(self.version, Version::Wide)
    }

    pub fn range(&self, v: Val) -> Range {
        match self.version {
            Version::Fast { ranges, .. } => ranges.at(self.now, v),
            Version::Wide => Range::ALL,
        }
    }

    fn known(&self, v: Val) -> Option<i64> {
        match self.f.op(v) {
            Op::Int(value) => Some(value),
            _ => None,
        }
    }

    pub fn line(&mut self, text: std::fmt::Arguments) {
        let _ = writeln!(self.out, "  {text}");
    }

    /// Adds an instruction with a new name for its result.
    pub fn value(&mut self, text: std::fmt::Arguments) -> String {
        let name = self.new_name();
        let _ = writeln!(self.out, "  {name} = {text}");
        name
    }

    fn new_name(&mut self) -> String {
        self.names += 1;
        format!("%t{}", self.names)
    }

    pub fn new_label(&mut self, what: &str) -> String {
        self.names += 1;
        format!("{what}{}", self.names)
    }

    pub fn start(&mut self, label: String) {
        let _ = writeln!(self.out, "{label}:");
        self.label = label;
    }

    fn stop_if(&mut self, test: &str, v: Val, failure: Option<Failure>) {
        self.stop_with(test, Some(v), failure, None);
    }

    fn stop_with(&mut self, test: &str, v: Option<Val>, failure: Option<Failure>, message: Option<u32>) {
        let (stop, fine) = (self.new_label("stop"), self.new_label("fine"));
        let site = self.constants.site(self.f, v, failure, message);
        self.line(format_args!("br i1 {test}, label %{stop}, label %{fine}, {NEVER}"));
        let _ = writeln!(self.cold, "{stop}:\n  call {RUNTIME}void @typhon_stop(ptr {site})\n  unreachable");
        self.start(fine);
    }

    /// If `test` holds, the result of `v` needs more than 64 bits, and the function goes on in its
    /// wide version.
    fn leave_if(&mut self, test: &str, v: Val) {
        let Version::Fast { exits, .. } = self.version else { unreachable!("this is the wide version") };
        let exit = exits.find(v).expect("every operation that can leave has an exit");
        let (leave, fine) = (self.new_label("leave"), self.new_label("fine"));
        self.line(format_args!("br i1 {test}, label %{leave}, label %{fine}, {NEVER}"));
        let mut cold = format!("{leave}:\n");
        let needs = exits.needs(exit);
        if needs.len() > MOST_TAKEN {
            let site = self.constants.site(self.f, Some(v), Some(Failure::TooBig), None);
            let _ = writeln!(cold, "  call {RUNTIME}void @typhon_stop(ptr {site})\n  unreachable");
        } else {
            for v in needs.iter().copied().filter(|v| self.is_growing(*v)).collect::<Vec<_>>() {
                let after = self.new_label("known");
                self.write_back_to(v, &after, &mut cold);
            }
            needs.iter().for_each(|&v| self.write_length_to(v, &mut cold));
            let real = self.make_real(needs, &mut cold);
            needs.iter().enumerate().for_each(|(index, &v)| {
                let value = real.iter().find(|(of, _)| *of == v).map_or_else(|| self.get(v), |(_, name)| name.clone());
                let _ = writeln!(cold, "  store {} {value}, ptr {}", name(self.f.ty(v)), taken(index));
            });
            // An int that a function returned is in the context already.
            let ty = self.f.ty(v);
            if exit.after && ty != Type::Nothing && !(ty == Type::Int && matches!(self.f.op(v), Op::Call(..))) {
                let _ = writeln!(cold, "  store {} {}, ptr {}", name(ty), self.get(v), taken(RESULT as usize));
            }
            let returns = self.f.returns.map_or("void", name);
            let result = if self.f.returns.is_some() { format!("%{leave}r = ") } else { String::new() };
            let call = format!("tail call {OWN} {returns} @w{}(i64 {})", self.function, exit.point());
            let _ = writeln!(cold, "  {result}{call}");
            let value = if self.f.returns.is_some() { format!(" %{leave}r") } else { String::new() };
            let _ = writeln!(cold, "  ret {returns}{value}");
        }
        self.cold += &cold;
        self.start(fine);
    }

    fn can_leave(&self, v: Val) -> bool {
        matches!(self.version, Version::Fast { exits, .. } if exits.find(v).is_some())
    }

    /// Isn't 0 while objects have large numbers, and then it is no small word either.
    fn large(&mut self) -> String {
        self.value(format_args!("load i64, ptr getelementptr (i8, ptr @typhon_context, i64 {LARGE})"))
    }

    /// The function also goes on in its wide version if objects have large numbers after a call.
    fn leave_if_large(&mut self, v: Val) {
        if self.can_leave(v) {
            let large = self.large();
            let test = self.value(format_args!("icmp ne i64 {large}, 0"));
            self.leave_if(&test, v);
        }
    }

    /// The lowest number stands for a larger one that is in the context.
    fn leave_if_lowest(&mut self, value: &str, v: Val) {
        // Subtracting one overflows only for the lowest number. This is shorter than comparing.
        let both = self.value(format_args!("call {{ i64, i1 }} @llvm.ssub.with.overflow.i64(i64 {value}, i64 1)"));
        let test = self.value(format_args!("extractvalue {{ i64, i1 }} {both}, 1"));
        self.leave_if(&test, v);
    }

    /// Tests whether the stack is used up, see `standalone.rs` of the runtime.
    fn test_stack(&mut self) {
        let stack = self.value(format_args!("call i64 @llvm.read_register.i64(metadata !2)"));
        let bit = self.value(format_args!("and i64 {stack}, {}", 1u64 << STACK_BIT));
        let used_up = self.value(format_args!("icmp eq i64 {bit}, 0"));
        self.stop_with(&used_up, None, Some(Failure::Recursion), None);
    }

    /// `fast` if `test` holds, and otherwise the result of `slow`.
    pub fn or_else(&mut self, v: Val, test: &str, fast: &str, slow: impl FnOnce(&mut Self) -> String) {
        let (rare, after, before) = (self.new_label("rare"), self.new_label("after"), self.label.clone());
        self.line(format_args!("br i1 {test}, label %{after}, label %{rare}, {ALMOST_ALWAYS}"));
        self.start(rare);
        let slow = slow(self);
        let from = self.label.clone();
        self.line(format_args!("br label %{after}"));
        self.start(after);
        let ty = name(self.f.ty(v));
        self.line(format_args!("%v{} = phi {ty} [ {fast}, %{before} ], [ {slow}, %{from} ]", v.0));
    }

    pub fn runtime(&mut self, v: Val, which: Routine, args: &[String]) -> String {
        self.runtime_with(v, which, args, "")
    }

    /// The same for a call that almost never happens, so it shouldn't take registers from the rest.
    pub fn rare_runtime(&mut self, v: Val, which: Routine, args: &[String]) -> String {
        self.runtime_with(v, which, args, " cold")
    }

    fn runtime_with(&mut self, v: Val, which: Routine, args: &[String], how: &str) -> String {
        let mut list = String::from("ptr @typhon_context");
        for (arg, &ty) in args.iter().zip(which.params()) {
            let _ = write!(list, ", {} {arg}", name(ty));
        }
        if which.notes_place() {
            let _ = write!(list, ", ptr {}", self.constants.entries(self.f, v));
        }
        let target = format!("{RUNTIME}{} @typhon_{which:?}({list}){how}", name(which.returns()));
        let result = if which.returns() == Type::Nothing { String::new() } else { self.new_name() };
        let gives = if result.is_empty() { String::new() } else { format!("{result} = ") };
        if self.f.asks && which.asks() {
            // The routine can call a method that fails, and then this place belongs to the
            // traceback.
            self.passing_call(v, format_args!("{gives}invoke {target}"));
        } else {
            self.line(format_args!("{gives}call {target}"));
        }
        if which.fails() && !self.tested[v.0 as usize] {
            let test = self.has_failed();
            self.stop_if(&test, v, None);
        }
        result
    }

    /// Whether the last routine or function has failed.
    fn has_failed(&mut self) -> String {
        let failed = self.value(format_args!("load i64, ptr getelementptr (i8, ptr @typhon_context, i64 {FAILED})"));
        self.value(format_args!("icmp ne i64 {failed}, 0"))
    }

    fn end(&mut self, block: Block) {
        let goes_to = |to: Block| self.f.block(block).end.targets().any(|t| t.block == to);
        let is_way_back = |l: &&Loop| l.runs && l.header <= block && goes_to(l.header);
        let note = match self.f.loops.iter().find(is_way_back) {
            Some(l) => format!(", !llvm.loop !{}", self.constants.loop_note(self.function, l.header)),
            None => String::new(),
        };
        match self.f.block(block).end {
            End::Jump(to) => {
                let to = self.way(block, to.block);
                self.line(format_args!("br label %{to}{note}"));
            }
            End::Branch(test, yes, no) => {
                let test = self.get(test);
                let (yes, mut no) = (self.way(block, yes.block), self.way(block, no.block));
                if yes == no {
                    // Both ways need a label, because they can pass on different values.
                    no = format!("side{}", block.0);
                    let _ = writeln!(self.cold, "{no}:\n  br label %{yes}");
                }
                self.line(format_args!("br i1 {test}, label %{yes}, label %{no}{note}"));
            }
            End::Return(Some(v)) => {
                if self.is_growing(v) {
                    self.write_back(v);
                }
                let (ty, value) = (name(self.f.ty(v)), self.get(v));
                self.line(format_args!("ret {ty} {value}"));
            }
            End::Return(None) => self.line(format_args!("ret void")),
            End::Never | End::Open => self.line(format_args!("unreachable")),
        }
    }

    fn op(&mut self, v: Val) {
        self.now = v;
        if self.only_note(v) || self.do_here(v) {
            return;
        }
        self.write_back_for(v);
        let f = self.f;
        let n = v.0;
        match f.op(v) {
            Op::Param | Op::Gone | Op::Int(_) | Op::Float(_) | Op::Bool(_) | Op::Null => {}
            Op::Binary(op, a, b) if f.ty(a) == Type::Float => {
                let op = match op {
                    Binary::Add => "fadd",
                    Binary::Sub => "fsub",
                    Binary::Mul => "fmul",
                    _ => "fdiv",
                };
                let (x, y) = (self.get(a), self.get(b));
                self.line(format_args!("%v{n} = {op} double {x}, {y}"));
            }
            Op::Binary(op, a, b) => self.ints(v, op, a, b),
            Op::Unary(op, a) => {
                let x = self.get(a);
                match op {
                    Unary::IntToFloat => self.line(format_args!("%v{n} = sitofp i64 {x} to double")),
                    Unary::BoolToInt => self.line(format_args!("%v{n} = zext i1 {x} to i64")),
                    Unary::Not => self.line(format_args!("%v{n} = xor i1 {x}, true")),
                    Unary::Negate => self.line(format_args!("%v{n} = fneg double {x}")),
                    Unary::Absolute if f.ty(a) == Type::Float => {
                        self.line(format_args!("%v{n} = call double @llvm.fabs.f64(double {x})"));
                    }
                    Unary::Absolute => self.line(format_args!("%v{n} = call i64 @llvm.abs.i64(i64 {x}, i1 true)")),
                    Unary::CheckedAbsolute => {
                        self.leave_if_lowest(&x, v);
                        self.line(format_args!("%v{n} = call i64 @llvm.abs.i64(i64 {x}, i1 true)"));
                    }
                    Unary::BitLength => {
                        let size = self.value(format_args!("call i64 @llvm.abs.i64(i64 {x}, i1 false)"));
                        let zeros = self.value(format_args!("call i64 @llvm.ctlz.i64(i64 {size}, i1 false)"));
                        self.line(format_args!("%v{n} = sub i64 64, {zeros}"));
                    }
                    Unary::BitCount => {
                        let size = self.value(format_args!("call i64 @llvm.abs.i64(i64 {x}, i1 false)"));
                        self.line(format_args!("%v{n} = call i64 @llvm.ctpop.i64(i64 {size})"));
                    }
                    Unary::CheckedTruncate => {
                        let size = self.value(format_args!("call double @llvm.fabs.f64(double {x})"));
                        // This also holds for NaN.
                        let end = float(9223372036854775808.0);
                        let too_large = self.value(format_args!("fcmp uge double {size}, {end}"));
                        self.leave_if(&too_large, v);
                        self.line(format_args!("%v{n} = fptosi double {x} to i64"));
                    }
                    Unary::Truncate => self.line(format_args!("%v{n} = fptosi double {x} to i64")),
                    Unary::Nearest => {
                        self.line(format_args!("%v{n} = call double @llvm.roundeven.f64(double {x})"));
                    }
                    Unary::Floor => self.line(format_args!("%v{n} = call double @llvm.floor.f64(double {x})")),
                    Unary::Root => self.line(format_args!("%v{n} = call double @llvm.sqrt.f64(double {x})")),
                    Unary::IntToWord | Unary::WordToInt | Unary::Moved | Unary::Known => self.same(v, &x),
                    Unary::IsSmall => {
                        let test = self.are_small(&[&x]);
                        self.same(v, &test);
                    }
                }
            }
            Op::Compare(order, a, b) if f.ty(a) == Type::Float => {
                let (x, y) = (self.get(a), self.fenced(order, a, b));
                self.line(format_args!("%v{n} = fcmp {} double {x}, {y}", float_order(order)));
            }
            Op::Compare(order, a, b) => {
                let (x, y, ty) = (self.get(a), self.get(b), f.ty(a));
                self.line(format_args!("%v{n} = icmp {} {} {x}, {y}", int_order(order, ty), name(ty)));
            }
            Op::CompareMixed(order, a, b) => self.compare_mixed(v, order, a, b),
            Op::Select(..) | Op::Within(..) if self.is_in_index(v) => {}
            Op::Check(_, failure, message) if let Some(index) = self.index_of(v) => {
                self.check_index(index, |t, test| t.stop_with(test, Some(v), Some(failure), message));
            }
            Op::Select(test, a, b) => {
                let (test, ty, x, y) = (self.get(test), name(f.ty(a)), self.get(a), self.get(b));
                self.line(format_args!("%v{n} = select i1 {test}, {ty} {x}, {ty} {y}"));
            }
            Op::Check(test, ..) if self.check_later(v, test) => {}
            Op::Check(test, failure, message) => {
                let test = self.get(test);
                let wrong = self.value(format_args!("xor i1 {test}, true"));
                self.stop_with(&wrong, Some(v), Some(failure), message);
            }
            Op::Load(global) => {
                self.line(format_args!("%v{n} = load {}, ptr @g{global}", name(f.ty(v))));
                if self.can_leave(v) {
                    self.leave_if_lowest(&format!("%v{n}"), v);
                }
            }
            Op::Store(global, a) => {
                let (ty, x) = (name(f.ty(a)), self.get(a));
                if self.can_leave(v) {
                    self.leave_if_lowest(&x, v);
                }
                self.line(format_args!("store {ty} {x}, ptr @g{global}"));
            }
            Op::Call(callee, args) => {
                let (target, more) = self.callee(callee, f.list(args));
                let args: Vec<String> = f.list(args).iter().chain(&more).map(|&a| self.arg(a)).collect();
                self.call(v, &format!("%v{n}"), &target, callee, &args.join(", "));
                match self.can_leave(v) {
                    true if f.ty(v) == Type::Int => self.leave_if_lowest(&format!("%v{n}"), v),
                    true => self.leave_if_large(v),
                    false => {}
                }
            }
            Op::Wide(callee, args, is_careful) => self.wide_call(v, callee, args, is_careful),
            Op::Taken(index) => {
                self.line(format_args!("%v{n} = load {}, ptr {}", name(f.ty(v)), taken(index as usize)));
            }
            Op::Text(text) => {
                let text = self.constants.literal(&f.texts[text as usize]);
                self.same(v, &text);
            }
            Op::Table(table) => {
                let table = self.constants.table(&f.tables[table as usize]);
                self.same(v, &table);
            }
            Op::Whole(shape) => {
                let object = self.constants.whole(shape);
                self.same(v, &object);
            }
            Op::Huge(text) if self.is_wide() => {
                let text = &f.texts[text as usize];
                let args = [self.constants.bytes(text.as_bytes()), text.len().to_string()];
                let result = self.value(format_args!(
                    "call {RUNTIME}i64 @typhon_WordParse(ptr @typhon_context, i64 ptrtoint (ptr {} to i64), i64 {})",
                    args[0], args[1]
                ));
                self.same(v, &result);
            }
            Op::Huge(_) => {
                self.leave_if("true", v);
                self.same(v, "0");
            }
            Op::Runtime(Routine::ForgetNote, _) => {
                self.line(format_args!("store i64 0, ptr getelementptr (i8, ptr @typhon_context, i64 {FAILED})"));
            }
            Op::Runtime(which, args) => {
                let list = f.list(args).to_vec();
                self.routine(v, which, &list);
            }
            Op::Get(object, offset) => {
                let from = self.address(object, "i8", offset);
                self.load(v, &from, place::place(f, f.op(v)));
            }
            Op::Set(object, offset, a) => {
                let to = self.address(object, "i8", offset);
                self.store(a, &to, place::place(f, f.op(v)));
            }
            Op::Part(Part::Length, text) if self.is_growing(text) => self.growing_length(v, text),
            Op::Part(part, list) if let Some(known) = self.known_part(v, part, list) => self.same(v, &known),
            Op::Part(part, list) if let Some(variable) = self.variable(part, list) => {
                self.line(format_args!("%v{n} = load {}, ptr {variable}", name(f.ty(v))));
            }
            Op::Part(part, list) => {
                let from = self.address(list, "i8", layout::PARTS[part as usize]);
                self.load(v, &from, place::place(f, f.op(v)));
            }
            // `follow_lists` writes the length to its variable.
            Op::SetLength(list, _) if self.is_lazy(list) => {}
            Op::SetLength(list, length) => {
                let to = self.address(list, "i8", layout::PARTS[Part::Length as usize]);
                self.store(length, &to, place::place(f, f.op(v)));
            }
            Op::At(_, index, _) if let Some(items) = self.made_items(v) => {
                let index = self.get(index);
                let from = self.value(format_args!("getelementptr inbounds i64, ptr {items}, i64 {index}"));
                self.load(v, &from, place::items(f.ty(v)));
            }
            Op::At(items, index, slot) => {
                let from = self.item(items, index, f.ty(v), slot);
                if slot == Slot::BYTE {
                    let note = self.constants.memory_note(place::items(f.ty(v)));
                    let byte = self.value(format_args!("load i8, ptr {from}, !tbaa !{note}"));
                    self.line(format_args!("%v{n} = zext i8 {byte} to i64"));
                    return;
                }
                self.load(v, &from, place::items(f.ty(v)));
            }
            Op::Put(items, index, a, slot) => {
                let to = self.item(items, index, f.ty(a), slot);
                if slot == Slot::BYTE {
                    let (value, note) = (self.get(a), self.constants.memory_note(place::items(f.ty(a))));
                    let byte = self.value(format_args!("trunc i64 {value} to i8"));
                    self.line(format_args!("store i8 {byte}, ptr {to}, !tbaa !{note}"));
                    return;
                }
                self.store(a, &to, place::items(f.ty(a)));
            }
            Op::Give(part, a) => {
                let (ty, value, note) = (name(f.ty(a)), self.get(a), self.constants.memory_note(place::extra(part)));
                self.line(format_args!("store {ty} {value}, ptr {}, !tbaa !{note}", extra(part)));
            }
            Op::Extra(part) => {
                let (ty, note) = (name(f.ty(v)), self.constants.memory_note(place::extra(part)));
                self.line(format_args!("%v{n} = load {ty}, ptr {}, !tbaa !{note}", extra(part)));
            }
            Op::Failed(_) => {
                let failed = self.has_failed();
                self.same(v, &failed);
            }
            Op::Group(_) | Op::Field(..) => unreachable!("`split` takes these apart"),
            Op::Within(index, length) => {
                let (index, length) = (self.get(index), self.get(length));
                self.line(format_args!("%v{n} = icmp ult i64 {index}, {length}"));
            }
            Op::Print(text) => {
                let text = &f.texts[text as usize];
                let bytes = self.constants.bytes(text.as_bytes());
                self.line(format_args!(
                    "call {RUNTIME}void @typhon_PrintText(ptr @typhon_context, i64 ptrtoint (ptr {bytes} to i64), i64 {})",
                    text.len()
                ));
            }
        }
    }

    fn address(&mut self, base: Val, ty: &str, index: impl std::fmt::Display) -> String {
        let base = self.get(base);
        self.value(format_args!("getelementptr inbounds {ty}, ptr {base}, i64 {index}"))
    }

    /// The address of a part of an item.
    fn item(&mut self, items: Val, index: Val, ty: Type, slot: Slot) -> String {
        let index = self.get(index);
        if slot == Slot::BYTE || slot == Slot::WHOLE {
            let is_small = ty == Type::Bool || slot == Slot::BYTE;
            return self.address(items, if is_small { "i8" } else { "i64" }, index);
        }
        let index = format_args!("{index}, i64 {}", slot.at).to_string();
        self.address(items, &format!("[{} x i64]", slot.width), index)
    }

    fn load(&mut self, v: Val, from: &str, place: u32) {
        let (ty, note) = (name(self.f.ty(v)), self.constants.memory_note(place));
        self.line(format_args!("%v{} = load {ty}, ptr {from}, !tbaa !{note}", v.0));
    }

    fn store(&mut self, a: Val, to: &str, place: u32) {
        let (ty, value, note) = (name(self.f.ty(a)), self.get(a), self.constants.memory_note(place));
        self.line(format_args!("store {ty} {value}, ptr {to}, !tbaa !{note}"));
    }

    fn fast_map_find_object(&mut self, v: Val, list: &[Val], args: &[String]) -> bool {
        let Type::Ref(shape) = self.f.ty(list[0]) else { return false };
        let Some((entry_size, _)) = self.constants.identity_maps.get(shape.0 as usize).copied().flatten() else {
            return false;
        };
        if !self.constants.needs_map_find_place.contains(&entry_size) {
            self.constants.needs_map_find_place.push(entry_size);
        }
        self.line(format_args!(
            "%v{} = call {OWN} i64 @map_find_place_{entry_size}(ptr {}, ptr {})",
            v.0, args[0], args[1]
        ));
        true
    }

    fn fast_map_place_object(&mut self, v: Val, list: &[Val], args: &[String]) -> bool {
        let Type::Ref(shape) = self.f.ty(list[0]) else { return false };
        let Some((entry_size, is_dict)) = self.constants.identity_maps.get(shape.0 as usize).copied().flatten() else {
            return false;
        };
        if is_dict && entry_size > 32 {
            return false;
        }
        if !self.constants.needs_map_place_identity.contains(&(entry_size, is_dict)) {
            self.constants.needs_map_place_identity.push((entry_size, is_dict));
        }
        let dict_flag = usize::from(is_dict);
        self.line(format_args!(
            "%v{} = call {OWN} i64 @map_place_identity_{entry_size}_{dict_flag}(ptr {}, ptr {})",
            v.0, args[0], args[1]
        ));
        if !self.tested[v.0 as usize] {
            let test = self.has_failed();
            self.stop_if(&test, v, None);
        }
        true
    }

    fn fast_map_place_text(&mut self, v: Val, list: &[Val], args: &[String]) -> bool {
        let Type::Ref(shape) = self.f.ty(list[0]) else { return false };
        let Some((entry_size, is_dict)) = self.constants.text_maps.get(shape.0 as usize).copied().flatten() else {
            return false;
        };
        if is_dict && entry_size > 32 {
            return false;
        }
        if !self.constants.needs_map_place_text.contains(&(entry_size, is_dict)) {
            self.constants.needs_map_place_text.push((entry_size, is_dict));
        }
        let dict_flag = usize::from(is_dict);
        self.line(format_args!(
            "%v{} = call {OWN} i64 @map_place_text_{entry_size}_{dict_flag}(ptr {}, ptr {})",
            v.0, args[0], args[1]
        ));
        if !self.tested[v.0 as usize] {
            let test = self.has_failed();
            self.stop_if(&test, v, None);
        }
        true
    }

    fn fast_map_place_int(&mut self, v: Val, list: &[Val], args: &[String]) -> bool {
        let Type::Ref(shape) = self.f.ty(list[0]) else { return false };
        let Some(entry_size) = self.constants.int_dicts.get(shape.0 as usize).copied().flatten() else {
            return false;
        };
        if entry_size > 32 {
            return false;
        }
        if !self.constants.needs_map_place_int.contains(&entry_size) {
            self.constants.needs_map_place_int.push(entry_size);
        }
        self.line(format_args!(
            "%v{} = call {OWN} i64 @map_place_int_{entry_size}(ptr {}, i64 {})",
            v.0, args[0], args[1]
        ));
        if !self.tested[v.0 as usize] {
            let test = self.has_failed();
            self.stop_if(&test, v, None);
        }
        true
    }

    fn fast_map_find(&mut self, v: Val, which: Routine, list: &[Val], args: &[String]) -> bool {
        let (map, key) = (&args[0], &args[1]);
        let found = if which == Routine::MapFindText
            && let Type::Ref(shape) = self.f.ty(list[0])
            && let Some((entry_size, _)) = self.constants.text_maps.get(shape.0 as usize).copied().flatten()
        {
            if !self.constants.needs_map_find_text.contains(&entry_size) {
                self.constants.needs_map_find_text.push(entry_size);
            }
            self.value(format_args!("call {OWN} i64 @map_find_text_{entry_size}(ptr {map}, ptr {key})"))
        } else if which == Routine::MapFindInt
            && let Type::Ref(shape) = self.f.ty(list[0])
            && let Some(entry_size) = self.constants.int_dicts.get(shape.0 as usize).copied().flatten()
        {
            if !self.constants.needs_map_find_int.contains(&entry_size) {
                self.constants.needs_map_find_int.push(entry_size);
            }
            self.value(format_args!("call {OWN} i64 @map_find_int_{entry_size}(ptr {map}, i64 {key})"))
        } else {
            return false;
        };
        self.same(v, &found);
        true
    }

    /// Changes how many owners an object has, if there is one.
    fn count_owner(&mut self, v: Val, which: Routine, object: &str, can_be_code: bool) {
        let (some, after) = (self.new_label("some"), self.new_label("after"));
        let is_none = self.value(format_args!("icmp eq ptr {object}, null"));
        self.line(format_args!("br i1 {is_none}, label %{after}, label %{some}"));
        self.start(some);
        if which == Routine::Keep {
            let note = self.constants.memory_note(place::HEADER);
            let header = self.value(format_args!("load i64, ptr {object}, !tbaa !{note}"));
            if can_be_code {
                let counts = self.new_label("counts");
                let flag = self.value(format_args!("and i64 {header}, {}", layout::FOREVER));
                let is_forever = self.value(format_args!("icmp ne i64 {flag}, 0"));
                self.line(format_args!("br i1 {is_forever}, label %{after}, label %{counts}"));
                self.start(counts);
            }
            let more = self.value(format_args!("add i64 {header}, 1"));
            self.line(format_args!("store i64 {more}, ptr {object}, !tbaa !{note}"));
        } else {
            self.runtime(v, which, &[object.to_string()]);
        }
        self.line(format_args!("br label %{after}"));
        self.start(after);
    }

    /// The landing pad of the call holds its place in the source. The code there never runs, but it
    /// has a trap so that LLVM doesn't remove it.
    fn call(&mut self, v: Val, result: &str, target: &str, callee: u32, args: &str) {
        let returns = self.program.signatures[callee as usize].returns;
        let result = if returns.is_some() { format!("{result} = ") } else { String::new() };
        // A traceback would show a call that is inlined into itself only once, so recursion isn't
        // inlined here. The compiler has already unrolled it where that is worth it.
        let recursive = self.program.recursive[callee as usize] && self.program.recursive[self.function as usize];
        let keep = if recursive { " noinline" } else { "" };
        self.passing_call(
            v,
            format_args!("{result}invoke {OWN} {} @{target}({args}){keep}", returns.map_or("void", name)),
        );
    }

    fn passing_call(&mut self, v: Val, call: std::fmt::Arguments) {
        let (passing, fine) = (self.new_label("passing"), self.new_label("fine"));
        self.line(format_args!("{call} to label %{fine} unwind label %{passing}"));
        let entries = self.constants.entries(self.f, v);
        let _ = writeln!(
            self.cold,
            "{passing}:\n  %{passing}e = landingpad {{ ptr, i32 }} catch ptr {entries}\n  call void @llvm.trap()\n  unreachable",
        );
        self.start(fine);
    }

    fn arg(&self, v: Val) -> String {
        format!("{} {}", name(self.f.ty(v)), self.get(v))
    }

    /// Whether all of these words are their own numbers.
    fn are_small(&mut self, words: &[&str]) -> String {
        let offset = 1i64 << 62;
        let mut all = String::from("0");
        for word in words {
            let moved = self.value(format_args!("add i64 {word}, {offset}"));
            all = if all == "0" { moved } else { self.value(format_args!("or i64 {all}, {moved}")) };
        }
        self.value(format_args!("icmp sge i64 {all}, 0"))
    }

    /// Calls the fast version of a function if all ints are small, and otherwise the wide one. If
    /// `is_careful` is set, large numbers in objects also need the wide one.
    fn wide_call(&mut self, v: Val, callee: u32, args: List, is_careful: bool) {
        let f = self.f;
        let list = f.list(args);
        let mut words: Vec<String> = list.iter().filter(|a| f.ty(**a) == Type::Word).map(|&a| self.get(a)).collect();
        if is_careful {
            words.push(self.large());
        }
        let small = self.are_small(&words.iter().map(|w| &**w).collect::<Vec<_>>());
        let (fast, wide, after) = (self.new_label("fast"), self.new_label("wide"), self.new_label("after"));
        self.line(format_args!("br i1 {small}, label %{fast}, label %{wide}"));
        self.start(fast.clone());
        let args: Vec<String> = list.iter().map(|&a| self.arg(a)).collect();
        self.call(v, &format!("%{fast}r"), &format!("f{callee}"), callee, &args.join(", "));
        let first = self.label.clone();
        self.line(format_args!("br label %{after}"));
        self.start(wide.clone());
        for (index, &a) in list.iter().enumerate() {
            let (ty, value) = (f.ty(a), self.get(a));
            self.line(format_args!("store {} {value}, ptr {}", name(ty), taken(index)));
        }
        self.call(v, &format!("%{wide}r"), &format!("w{callee}"), callee, &format!("i64 {START}"));
        let second = self.label.clone();
        self.line(format_args!("br label %{after}"));
        self.start(after);
        if f.ty(v) != Type::Nothing {
            let ty = name(f.ty(v));
            self.line(format_args!("%v{} = phi {ty} [ %{fast}r, %{first} ], [ %{wide}r, %{second} ]", v.0));
        }
    }

    /// Operations on words that rarely need the routine. `None` if this one always does.
    fn word_routine(&mut self, v: Val, which: Routine, list: &[Val], args: &[String]) -> Option<()> {
        let known = |this: &Self, index: usize| match this.f.op(list[index]) {
            Op::Unary(Unary::IntToWord, int) => this.known(int),
            _ => None,
        };
        let all: Vec<&str> = args.iter().map(|a| &**a).collect();
        let (fast, test) = match which {
            Routine::WordAdd | Routine::WordSub | Routine::WordAnd | Routine::WordOr | Routine::WordXor => {
                let op = match which {
                    Routine::WordAdd => "add",
                    Routine::WordSub => "sub",
                    Routine::WordAnd => "and",
                    Routine::WordOr => "or",
                    _ => "xor",
                };
                let result = self.value(format_args!("{op} i64 {}, {}", args[0], args[1]));
                let test = self.are_small(&[&args[0], &args[1], &result]);
                (result, test)
            }
            Routine::WordMul => {
                let (x, y) = (&args[0], &args[1]);
                let both =
                    self.value(format_args!("call {{ i64, i1 }} @llvm.smul.with.overflow.i64(i64 {x}, i64 {y})"));
                let over = self.value(format_args!("extractvalue {{ i64, i1 }} {both}, 1"));
                let product = self.value(format_args!("extractvalue {{ i64, i1 }} {both}, 0"));
                let small = self.are_small(&[x, y, &product]);
                let fits = self.value(format_args!("xor i1 {over}, true"));
                (product, self.value(format_args!("and i1 {small}, {fits}")))
            }
            Routine::WordShr if known(self, 1).is_some_and(|by| (0..64).contains(&by)) => {
                let result = self.value(format_args!("ashr i64 {}, {}", args[0], args[1]));
                (result, self.are_small(&all[..1]))
            }
            Routine::WordFloorDiv | Routine::WordMod if known(self, 1).is_none_or(|by| by != 0) => {
                self.word_divide(v, which, args, known(self, 1).filter(|by| *by > 0));
                return Some(());
            }
            // The difference of two small numbers always fits.
            Routine::WordCompare => {
                let result = self.value(format_args!("sub i64 {}, {}", args[0], args[1]));
                (result, self.are_small(&all))
            }
            Routine::WordToFloat => {
                let result = self.value(format_args!("sitofp i64 {} to double", args[0]));
                (result, self.are_small(&all))
            }
            Routine::WordNew | Routine::WordInto | Routine::WordAnswer => (args[0].clone(), self.are_small(&all)),
            Routine::WordGive => {
                let large = self.large();
                (args[0].clone(), self.are_small(&[&args[0], &large]))
            }
            Routine::WordLoad
            | Routine::WordStore
            | Routine::WordGet
            | Routine::WordSet
            | Routine::WordExtra
            | Routine::WordMore => (args[1].clone(), self.are_small(&all[1..])),
            Routine::WordKeep | Routine::WordDrop => {
                let small = self.are_small(&all);
                let (rare, after) = (self.new_label("rare"), self.new_label("after"));
                self.line(format_args!("br i1 {small}, label %{after}, label %{rare}"));
                self.start(rare);
                self.runtime(v, which, args);
                self.line(format_args!("br label %{after}"));
                self.start(after);
                return Some(());
            }
            _ => return None,
        };
        self.or_else(v, &test, &fast, |this| this.runtime(v, which, args));
        Some(())
    }

    fn word_divide(&mut self, v: Val, which: Routine, args: &[String], by: Option<i64>) {
        let small = self.are_small(&[&args[0], &args[1]]);
        // The divisor is neither 0 nor -1. Dividing the lowest small word by -1 gives a large one.
        let more = self.value(format_args!("add i64 {}, 1", args[1]));
        let usual = self.value(format_args!("icmp ugt i64 {more}, 1"));
        let test = self.value(format_args!("and i1 {small}, {usual}"));
        let (fast, slow, after) = (self.new_label("fast"), self.new_label("slow"), self.new_label("after"));
        self.line(format_args!("br i1 {test}, label %{fast}, label %{slow}"));
        self.start(fast.clone());
        let op = if which == Routine::WordMod { Binary::Mod } else { Binary::FloorDiv };
        let quick = match by {
            Some(by) => self.divide_by(op, &args[0], by),
            None => self.divide(op, &args[0], &args[1], &args[1]),
        };
        self.line(format_args!("br label %{after}"));
        self.start(slow);
        let result = self.runtime(v, which, args);
        let from = self.label.clone();
        self.line(format_args!("br label %{after}"));
        self.start(after);
        self.line(format_args!("%v{} = phi i64 [ {quick}, %{fast} ], [ {result}, %{from} ]", v.0));
    }

    /// Calls a routine. Some have a short answer for almost every case, which is computed here.
    fn routine(&mut self, v: Val, which: Routine, list: &[Val]) {
        let args: Vec<String> = list.iter().map(|&a| self.get(a)).collect();
        if self.word_routine(v, which, list, &args).is_some() {
            return;
        }
        match which {
            _ if which.grows() => {
                let result = self.runtime(v, which, &args);
                if self.tested[v.0 as usize] {
                    // If an exception is pending, the wide version isn't needed.
                    let is_lowest = self.value(format_args!("icmp eq i64 {result}, {}", i64::MIN));
                    let failed = self.has_failed();
                    let works = self.value(format_args!("xor i1 {failed}, true"));
                    let leaves = self.value(format_args!("and i1 {is_lowest}, {works}"));
                    self.leave_if(&leaves, v);
                } else {
                    self.leave_if_lowest(&result, v);
                }
                self.same(v, &result);
            }
            Routine::RangeLength if self.known(list[2]).is_some_and(|step| step != 0) => {
                let step = self.known(list[2]).expect("just checked");
                let (low, high) = if step > 0 { (&args[0], &args[1]) } else { (&args[1], &args[0]) };
                let distance = self.value(format_args!("sub i64 {high}, {low}"));
                let last = self.value(format_args!("sub i64 {distance}, 1"));
                let rounds = self.value(format_args!("udiv i64 {last}, {}", step.unsigned_abs()));
                let rounds = self.value(format_args!("add i64 {rounds}, 1"));
                let any = self.value(format_args!("icmp slt i64 {low}, {high}"));
                self.line(format_args!("%v{} = select i1 {any}, i64 {rounds}, i64 0", v.0));
            }
            Routine::New
                if let Some(maker) = self.known(list[0]).and_then(|shape| self.constants.maker(shape as u16)) =>
            {
                self.line(format_args!("%v{} = call {OWN} ptr {maker}()", v.0));
                self.leave_if_large(v);
            }
            Routine::Drop
                if let Some(loser) = self.constants.loser(
                    self.f.ty(list[0]),
                    self.f.is_placed(list[0]),
                    self.program.acts_at_ends(),
                ) =>
            {
                // Most functions end with letting go of what they have. To repeat the code there
                // costs more time to compile than it saves.
                let is_once = self.f.depth(self.f.home(self.now)) == 0;
                let how = if is_once { " noinline" } else { "" };
                self.line(format_args!("call {OWN} void {loser}(ptr {}){how}", args[0]));
                self.leave_if_large(v);
            }
            Routine::Keep if let Some((object, at)) = self.origin_that_ends(list[0]) => {
                self.move_out(v, object, at, &args[0], self.f.can_be_code(list[0]));
            }
            Routine::Keep | Routine::Drop => {
                self.count_owner(v, which, &args[0], self.f.can_be_code(list[0]));
                self.leave_if_large(v);
            }
            Routine::KeepOpen => {}
            Routine::KeepInt => self.keep("i64", &args[0]),
            Routine::KeepObject => self.keep("ptr", &args[0]),
            Routine::KeepFloat => {
                let bits = self.value(format_args!("bitcast double {} to i64", args[0]));
                self.keep("i64", &bits);
            }
            Routine::HideInt => {
                let hidden = self.hide(&args[0]);
                self.same(v, &hidden);
            }
            Routine::HideFloat => {
                let bits = self.value(format_args!("bitcast double {} to i64", args[0]));
                let hidden = self.hide(&bits);
                self.line(format_args!("%v{} = bitcast i64 {hidden} to double", v.0));
            }
            Routine::ListNew
                if !self.program.acts_at_ends()
                    && !self.can_leave(v)
                    && self.known(list[1]) == Some(0)
                    && let Some(room) = self.append_count(v) =>
            {
                // ListNew counts the reserved items. Expose only the initialized prefix as they are appended.
                let address = self.runtime(v, Routine::ListNew, &[args[0].clone(), room.to_string()]);
                let length = self.field(&address, layout::PARTS[Part::Length as usize]);
                self.line(format_args!("store i64 0, ptr {length}"));
                self.same(v, &address);
            }
            Routine::MapFindInt | Routine::MapFindText
                if !self.can_leave(v) && self.fast_map_find(v, which, list, &args) => {}
            Routine::MapPlaceText if !self.can_leave(v) && self.fast_map_place_text(v, list, &args) => {}
            Routine::MapPlaceInt if !self.can_leave(v) && self.fast_map_place_int(v, list, &args) => {}
            Routine::MapFindObject if !self.can_leave(v) && self.fast_map_find_object(v, list, &args) => {}
            Routine::MapPlaceObject if !self.can_leave(v) && self.fast_map_place_object(v, list, &args) => {}
            Routine::Letter => self.text_letter(v, list[0], &args),
            Routine::TextEqual | Routine::TextCompare if self.compare_literal(v, which, list, &args) => {}
            Routine::TextCode => self.text_code(v, &args),
            Routine::TextAdd | Routine::TextPush => self.text_add(v, which, list, &args),
            _ => {
                let result = self.runtime(v, which, &args);
                self.same(v, &result);
                self.leave_if_large(v);
            }
        }
    }

    /// The object that a value was read from right before this, and its place there, if that object
    /// loses an owner right after this and could be freed without the runtime.
    fn origin_that_ends(&mut self, value: Val) -> Option<(Val, u32)> {
        let (f, next) = (self.f, Val(self.now.0 + 1));
        let (Op::Get(object, at), Some(Op::Runtime(Routine::Drop, args))) = (f.op(value), f.ops.get(next.0 as usize))
        else {
            return None;
        };
        let is_next = value.0 + 1 == self.now.0 && f.list(*args)[0] == object && f.home(value) == f.home(next);
        let is_plain = self.constants.header_of_last(f.ty(object)).is_some() && !self.program.acts_at_ends();
        (is_next && is_plain).then_some((object, at))
    }

    /// Adds an owner to a value from an object that loses one next. If that was its last, the
    /// object doesn't need the value any more, and gives up its own instead.
    fn move_out(&mut self, v: Val, object: Val, at: u32, value: &str, can_be_code: bool) {
        let (moves, stays, after) = (self.new_label("moves"), self.new_label("stays"), self.new_label("moved"));
        let note = self.constants.memory_note(place::HEADER);
        let last = self.constants.header_of_last(self.f.ty(object)).expect("it was there before");
        let header = self.value(format_args!("load i64, ptr %v{}, !tbaa !{note}", object.0));
        let is_last = self.value(format_args!("icmp eq i64 {header}, {last}"));
        self.line(format_args!("br i1 {is_last}, label %{moves}, label %{stays}"));
        self.start(moves);
        let place = self.value(format_args!("getelementptr i8, ptr %v{}, i64 {at}", object.0));
        self.line(format_args!("store ptr null, ptr {place}"));
        self.line(format_args!("br label %{after}"));
        self.start(stays);
        self.count_owner(v, Routine::Keep, value, can_be_code);
        self.line(format_args!("br label %{after}"));
        self.start(after);
    }

    /// Assembly without any instructions. As far as LLVM knows, it needs the value and changes
    /// everything in memory.
    fn keep(&mut self, ty: &str, value: &str) {
        self.line(format_args!("call void asm sideeffect \"\", \"r,~{{memory}}\"({ty} {value}) nounwind"));
    }

    /// The same number, but as far as LLVM knows, it is the result of an unknown instruction.
    fn hide(&mut self, value: &str) -> String {
        self.value(format_args!("call i64 asm sideeffect \"\", \"=r,0\"(i64 {value}) nounwind"))
    }

    /// Gives an operation the value of something that has another name.
    pub fn same(&mut self, v: Val, value: &str) {
        match self.f.ty(v) {
            Type::Nothing => {}
            Type::Float => self.line(format_args!("%v{} = bitcast double {value} to double", v.0)),
            ty => self.line(format_args!("%v{} = bitcast {1} {value} to {1}", v.0, name(ty))),
        }
    }

    /// A test for the values that aren't known to be exact as floats.
    fn test_exact(&mut self, values: &[Val]) -> Option<String> {
        let mut all: Option<String> = None;
        for &v in values {
            if self.range(v).within(Range::new(-EXACT, EXACT)) {
                continue;
            }
            let x = self.get(v);
            let moved = self.value(format_args!("add i64 {x}, {EXACT}"));
            let test = self.value(format_args!("icmp ule i64 {moved}, {}", 2 * EXACT));
            all = Some(match all {
                Some(all) => self.value(format_args!("and i1 {all}, {test}")),
                None => test,
            });
        }
        all
    }

    fn compare_mixed(&mut self, v: Val, order: Order, a: Val, b: Val) {
        let (x, y) = (self.get(a), self.get(b));
        let left = self.value(format_args!("sitofp i64 {x} to double"));
        let fast = self.value(format_args!("fcmp {} double {left}, {y}", float_order(order)));
        let Some(exact) = self.test_exact(&[a]) else { return self.same(v, &fast) };
        self.or_else(v, &exact, &fast, |this| {
            let found = this.runtime(v, Routine::CompareMixed, &[x, y]);
            let holds = this.value(format_args!("icmp {} i64 {found}, 0", int_order(order, Type::Int)));
            if !matches!(order, Order::Gt | Order::Ge) {
                return holds;
            }
            // 2 means that the float is NaN, and then only `!=` holds.
            let number = this.value(format_args!("icmp ne i64 {found}, 2"));
            this.value(format_args!("and i1 {holds}, {number}"))
        });
    }

    fn ints(&mut self, v: Val, op: Binary, a: Val, b: Val) {
        let (x, y, n) = (self.get(a), self.get(b), v.0);
        let ty = name(self.f.ty(a));
        match op {
            Binary::Add | Binary::Sub | Binary::Mul | Binary::Shl => {
                let word = match op {
                    Binary::Add => "add",
                    Binary::Sub => "sub",
                    Binary::Mul => "mul",
                    _ => "shl",
                };
                let nsw = if fits(op, self.range(a), self.range(b)) { "nsw " } else { "" };
                self.line(format_args!("%v{n} = {word} {nsw}i64 {x}, {y}"));
            }
            Binary::Shr => self.line(format_args!("%v{n} = ashr i64 {x}, {y}")),
            Binary::And => self.line(format_args!("%v{n} = and {ty} {x}, {y}")),
            Binary::Or => self.line(format_args!("%v{n} = or {ty} {x}, {y}")),
            Binary::Xor => self.line(format_args!("%v{n} = xor {ty} {x}, {y}")),
            Binary::CheckedAdd if self.range(a).lo >= 0 && self.range(b).lo >= 0 => self.checked_natural_add(v, &x, &y),
            Binary::CheckedAdd => self.checked(v, "sadd", &x, &y),
            Binary::CheckedSub => self.checked(v, "ssub", &x, &y),
            Binary::CheckedMul => match (self.known(a), self.known(b)) {
                (_, Some(times)) if times > 1 => self.checked_times(v, a, times),
                (Some(times), _) if times > 1 => self.checked_times(v, b, times),
                _ => self.checked(v, "smul", &x, &y),
            },
            Binary::CheckedShl => self.checked_shl(v, a, b),
            Binary::CheckedShr => {
                if self.range(b).lo < 0 {
                    let wrong = self.value(format_args!("icmp slt i64 {y}, 0"));
                    self.stop_if(&wrong, v, Some(Failure::NegativeShift));
                }
                // Shifting by more than 63 places gives the same result as 63.
                let places = self.value(format_args!("call i64 @llvm.umin.i64(i64 {y}, i64 63)"));
                self.line(format_args!("%v{n} = ashr i64 {x}, {places}"));
            }
            Binary::Div => {
                let quotient = match self.known(b) {
                    Some(by) => self.divide_natural(&x, by),
                    None => self.value(format_args!("udiv i64 {x}, {y}")),
                };
                self.same(v, &quotient);
            }
            Binary::Rem => {
                let rest = match self.known(b) {
                    Some(by) => {
                        let quotient = self.divide_natural(&x, by);
                        self.rest(&x, &quotient, by)
                    }
                    None => self.value(format_args!("urem i64 {x}, {y}")),
                };
                self.same(v, &rest);
            }
            Binary::CheckedFloorDiv | Binary::FloorDiv | Binary::Mod => self.checked_divide(v, op, a, b),
            Binary::Quotient | Binary::Ratio => {
                let top = self.value(format_args!("sitofp i64 {x} to double"));
                let bottom = self.value(format_args!("sitofp i64 {y} to double"));
                let fast = self.value(format_args!("fdiv double {top}, {bottom}"));
                let exact = if op == Binary::Ratio { self.test_exact(&[a, b]) } else { None };
                match exact {
                    Some(exact) => self.or_else(v, &exact, &fast, |this| this.runtime(v, Routine::Ratio, &[x, y])),
                    None => self.same(v, &fast),
                }
            }
        }
    }

    /// The right side of a comparison of floats.
    ///
    /// On ARM, LLVM turns `x if x < 0.0 else 0.0` into the instruction for the minimum of two
    /// numbers. That instruction treats -0.0 as lower than 0.0, and Python doesn't. Apple's clang
    /// 21 has this mistake, and LLVM 23 doesn't. So unless one side can't be zero, a fence hides
    /// from LLVM that the numbers it compares are the ones it chooses from. The fence costs nothing
    /// in the final code.
    fn fenced(&mut self, order: Order, a: Val, b: Val) -> String {
        let is_other = |v: Val| matches!(self.f.op(v), Op::Float(value) if value != 0.0);
        let y = self.get(b);
        if cfg!(not(target_arch = "aarch64")) || !matches!(order, Order::Lt | Order::Gt) || is_other(a) || is_other(b) {
            return y;
        }
        self.value(format_args!("call double @llvm.arithmetic.fence.f64(double {y})"))
    }

    fn checked(&mut self, v: Val, op: &str, x: &str, y: &str) {
        let both = self.value(format_args!("call {{ i64, i1 }} @llvm.{op}.with.overflow.i64(i64 {x}, i64 {y})"));
        let wrong = self.value(format_args!("extractvalue {{ i64, i1 }} {both}, 1"));
        self.leave_if(&wrong, v);
        self.line(format_args!("%v{} = extractvalue {{ i64, i1 }} {both}, 0", v.0));
    }

    /// If neither number is negative, a negative sum means that the result didn't fit. In loops
    /// this saves an instruction, because LLVM would add twice otherwise.
    fn checked_natural_add(&mut self, v: Val, x: &str, y: &str) {
        self.line(format_args!("%v{} = add nuw i64 {x}, {y}", v.0));
        let wrong = self.value(format_args!("icmp slt i64 %v{}, 0", v.0));
        self.leave_if(&wrong, v);
    }

    /// `a * times` fits if `a` isn't too far from zero, which is quicker to test.
    fn checked_times(&mut self, v: Val, a: Val, times: i64) {
        let x = self.get(a);
        let most = i64::MAX / times;
        let wrong = if self.range(a).lo >= 0 {
            self.value(format_args!("icmp ugt i64 {x}, {most}"))
        } else {
            let least = i64::MIN / times;
            let moved = self.value(format_args!("sub i64 {x}, {least}"));
            self.value(format_args!("icmp ugt i64 {moved}, {}", most.wrapping_sub(least) as u64))
        };
        self.leave_if(&wrong, v);
        self.line(format_args!("%v{} = mul nsw i64 {x}, {times}", v.0));
    }

    fn checked_shl(&mut self, v: Val, a: Val, b: Val) {
        let (x, y) = (self.get(a), self.get(b));
        let small = self.range(b).within(Range::new(0, 63));
        let by = if small { y.clone() } else { self.value(format_args!("and i64 {y}, 63")) };
        let shifted = self.value(format_args!("shl i64 {x}, {by}"));
        let back = self.value(format_args!("ashr i64 {shifted}, {by}"));
        let mut wrong = self.value(format_args!("icmp ne i64 {x}, {back}"));
        if !small {
            // The wide version also handles a negative distance.
            let far = self.value(format_args!("icmp ugt i64 {y}, 63"));
            wrong = self.value(format_args!("or i1 {wrong}, {far}"));
        }
        self.leave_if(&wrong, v);
        self.same(v, &shifted);
    }

    fn checked_divide(&mut self, v: Val, op: Binary, a: Val, b: Val) {
        let (x, y) = (self.get(a), self.get(b));
        if let Some(by) = self.known(b).filter(|by| *by > 0) {
            let result = self.divide_by(op, &x, by);
            return self.same(v, &result);
        }
        if self.range(b).has(0) {
            let zero = self.value(format_args!("icmp eq i64 {y}, 0"));
            self.stop_if(&zero, v, Some(Failure::DivideByZero));
        }
        // The lowest number divided by -1 is the only quotient that doesn't fit.
        let trouble = match self.version {
            Version::Fast { .. } => self.range(b).has(-1) && self.range(a).has(i64::MIN),
            // In the wide version, such numbers would be words.
            Version::Wide => false,
        };
        let mut by = y.clone();
        if trouble && op == Binary::Mod {
            let minus = self.value(format_args!("icmp eq i64 {y}, -1"));
            by = self.value(format_args!("select i1 {minus}, i64 1, i64 {y}"));
        } else if trouble {
            let minus = self.value(format_args!("icmp eq i64 {y}, -1"));
            let lowest = self.value(format_args!("icmp eq i64 {x}, {}", i64::MIN));
            let wrong = self.value(format_args!("and i1 {minus}, {lowest}"));
            self.leave_if(&wrong, v);
        }
        let result = self.divide(op, &x, &y, &by);
        self.same(v, &result);
    }

    /// Divides by a positive constant.
    fn divide_by(&mut self, op: Binary, x: &str, by: i64) -> String {
        // Flipping all bits of a negative number gives one that isn't negative. Flipping the
        // quotient again gives exactly the one that is rounded down.
        let sign = self.value(format_args!("ashr i64 {x}, 63"));
        let natural = self.value(format_args!("xor i64 {x}, {sign}"));
        let quotient = self.divide_natural(&natural, by);
        let quotient = self.value(format_args!("xor i64 {quotient}, {sign}"));
        if op == Binary::Mod { self.rest(x, &quotient, by) } else { quotient }
    }

    /// Python rounds down, and the processor rounds toward zero. `by` is `y`, or another number
    /// with the same results that the processor accepts.
    fn divide(&mut self, op: Binary, x: &str, y: &str, by: &str) -> String {
        let rest = self.value(format_args!("srem i64 {x}, {by}"));
        let some = self.value(format_args!("icmp ne i64 {rest}, 0"));
        let signs = self.value(format_args!("xor i64 {rest}, {y}"));
        let differ = self.value(format_args!("icmp slt i64 {signs}, 0"));
        let adjust = self.value(format_args!("and i1 {some}, {differ}"));
        if op == Binary::Mod {
            let more = self.value(format_args!("select i1 {adjust}, i64 {y}, i64 0"));
            self.value(format_args!("add i64 {rest}, {more}"))
        } else {
            let quotient = self.value(format_args!("sdiv i64 {x}, {by}"));
            let less = self.value(format_args!("sext i1 {adjust} to i64"));
            self.value(format_args!("add i64 {quotient}, {less}"))
        }
    }

    /// `x / size` for an `x` that isn't negative and a positive `size`.
    fn divide_natural(&mut self, x: &str, size: i64) -> String {
        let size = size as u64;
        if size.is_power_of_two() {
            return self.value(format_args!("lshr i64 {x}, {}", size.trailing_zeros()));
        }
        // LLVM would do the same, but for all 64 bits, which takes longer. Multiplying by the
        // inverse, rounded up, is exact for 63 bits (Granlund and Montgomery, 1994).
        let by = size.ilog2();
        let inverse = ((1u128 << (64 + by)) / size as u128 + 1) as u64;
        let wide = self.value(format_args!("zext i64 {x} to i128"));
        let product = self.value(format_args!("mul nuw i128 {wide}, {inverse}"));
        let high = self.value(format_args!("lshr i128 {product}, {}", 64 + by));
        self.value(format_args!("trunc i128 {high} to i64"))
    }

    fn rest(&mut self, x: &str, quotient: &str, by: i64) -> String {
        let product = self.value(format_args!("mul i64 {quotient}, {by}"));
        self.value(format_args!("sub i64 {x}, {product}"))
    }
}

/// The place in the context for one of the values that a wide version is called with.
pub fn taken(index: usize) -> String {
    format!("getelementptr (i8, ptr @typhon_context, i64 {})", TAKEN + 8 * index)
}

/// The place in the context for a further part of a result.
fn extra(part: u32) -> String {
    format!("getelementptr (i8, ptr @typhon_context, i64 {})", EXTRA + 8 * part as usize)
}

fn has_one_target(end: End) -> bool {
    matches!(end, End::Branch(_, yes, no) if yes.block == no.block)
}

/// The float as its bits, because LLVM's decimal numbers must be exact.
fn float(value: f64) -> String {
    format!("0x{:016X}", value.to_bits())
}

fn int_order(order: Order, ty: Type) -> &'static str {
    // `True` is more than `False`, but as a signed bit it would be -1.
    if ty == Type::Bool {
        return ["eq", "ne", "ult", "ule", "ugt", "uge"][order as usize];
    }
    ["eq", "ne", "slt", "sle", "sgt", "sge"][order as usize]
}

fn float_order(order: Order) -> &'static str {
    ["oeq", "une", "olt", "ole", "ogt", "oge"][order as usize]
}

/// Whether the result fits in 64 bits for all values that the sides can have.
fn fits(op: Binary, a: Range, b: Range) -> bool {
    let all = |f: fn(i128, i128) -> i128| {
        let corner = |x: i64, y: i64| i64::try_from(f(x.into(), y.into())).is_ok();
        corner(a.lo, b.lo) && corner(a.lo, b.hi) && corner(a.hi, b.lo) && corner(a.hi, b.hi)
    };
    match op {
        Binary::Add => all(|x, y| x + y),
        Binary::Sub => all(|x, y| x - y),
        Binary::Mul => all(|x, y| x * y),
        _ => b.within(Range::new(0, 63)) && all(|x, y| x << y),
    }
}
