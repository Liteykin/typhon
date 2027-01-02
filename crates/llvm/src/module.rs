//! The parts of a module around its functions: constants, variables, and the way out after an
//! error.

use crate::fresh::Fresh;
use crate::function::{Translator, Version, doubts, taken};
use crate::known::Lists;
use crate::maps::{emit_map_helpers, identity_maps, scalar_maps};
use std::collections::HashMap;
use std::fmt::Write;
use typhon_base::{Source, Span};
use typhon_check::Locals;
use typhon_ir::facts::{Body, facts};
use typhon_ir::{Block, Failure, Function, Outlook, Routine, Type, Val, exits, layout, widen};
use typhon_runtime::{LARGE, Objects};
use typhon_syntax::{Shown, shown};

/// Stops a program where a number isn't in the range that was proven, see [`doubts`]. The numbers
/// of the function and of the operation are in registers then, for a debugger.
const DOUBTS: &str = "
define internal void @doubt(i64 %v, i64 %lo, i64 %hi, i64 %f, i64 %op) noinline {
  %a = icmp slt i64 %v, %lo
  %b = icmp sgt i64 %v, %hi
  %c = or i1 %a, %b
  call void asm sideeffect \"\", \"r,r\"(i64 %f, i64 %op)
  br i1 %c, label %wrong, label %right
wrong:
  call void @llvm.trap()
  unreachable
right:
  ret void
}
define internal void @doubt_float(double %v, i64 %lo, i64 %hi, i64 %f, i64 %op, i1 %is_number) noinline {
  %none = fcmp uno double %v, %v
  br i1 %none, label %other, label %number
other:
  br i1 %is_number, label %wrong, label %right
wrong:
  call void @llvm.trap()
  unreachable
right:
  ret void
number:
  %bits = bitcast double %v to i64
  %below = icmp slt i64 %bits, 0
  %moved = sub i64 -9223372036854775808, %bits
  %place = select i1 %below, i64 %moved, i64 %bits
  call void @doubt(i64 %place, i64 %lo, i64 %hi, i64 %f, i64 %op)
  ret void
}
";

/// On x86-64, Windows has a convention of its own, where a function keeps ten registers for floats.
/// Programs use that of the other systems there too, like the runtime.
const IS_UNUSUAL: bool = cfg!(all(windows, target_arch = "x86_64"));

/// How the functions of a program call each other.
pub const OWN: &str = if IS_UNUSUAL { "x86_64_sysvcc" } else { "fastcc" };

/// How they call those of the runtime, and the other way around. A space follows if there is a word.
pub const RUNTIME: &str = if IS_UNUSUAL { "x86_64_sysvcc " } else { "" };

/// The function that would handle exceptions. It never runs, because the runtime reads the tables
/// itself. See `places.rs` of the runtime.
pub const PERSONALITY: &str = if cfg!(windows) { "typhon_personality" } else { "__gcc_personality_v0" };

/// The parts that are the same in every program.
const START: &str = "\
@typhon_context = external global i8
@typhon_letters = external constant i8

declare @RUNTIME void @typhon_start(ptr, ptr, i64)
declare @RUNTIME void @typhon_start_without_objects(ptr)
declare @RUNTIME void @typhon_stop(ptr) cold noreturn
declare @RUNTIME void @typhon_hook(i64, i64, ptr)
declare i32 @PERSONALITY(...)
declare void @llvm.trap() cold noreturn nounwind
declare i64 @llvm.read_register.i64(metadata)
declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64)
declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64)
declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64)
declare i64 @llvm.abs.i64(i64, i1)
declare i64 @llvm.bswap.i64(i64)
declare double @llvm.fabs.f64(double)
declare double @llvm.arithmetic.fence.f64(double)
declare i64 @llvm.umin.i64(i64, i64)
declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)
declare i64 @llvm.ctlz.i64(i64, i1)
declare i64 @llvm.ctpop.i64(i64)
declare double @llvm.roundeven.f64(double)
declare double @llvm.floor.f64(double)
declare double @llvm.sqrt.f64(double)
declare i32 @llvm.cttz.i32(i32, i1 immarg)
declare i64 @llvm.vector.reduce.or.v2i64(<2 x i64>)

define i32 @main() {
  call @RUNTIME void @START
  ret i32 0
}

define internal @RUNTIME void @start() #0 {
@HOOKS  call @OWN void @MODULE()
  ret void
}

";

/// What makes it possible to follow the calls on the stack. Windows has tables for that. It also
/// uses the memory right below the stack.
const FOLLOWED: &str = if cfg!(windows) { "uwtable noredzone" } else { "\"frame-pointer\"=\"all\"" };

/// Notes for branches that are never taken, and for those that almost always are.
const END: &str = "\
!0 = !{!\"branch_weights\", i32 1, i32 1048575}
!1 = !{!\"branch_weights\", i32 1048575, i32 1}
!3 = !{!\"llvm.loop.unroll.disable\"}
!4 = !{!\"memory\"}
";

const FIRST_NOTE: usize = 5;

pub fn text(program: &typhon_lower::Program, source: &Source) -> String {
    let mut locals = Locals::new(&program.tree.symbols);
    let mut functions = String::new();
    let all = program.compiled().into_iter().map(|function| {
        let mut ir = program.function(function, &mut locals);
        typhon_ir::choose_loops(&mut ir);
        (function, ir)
    });
    let (module, globals) = (program.module(), program.globals.len());
    let (bodies, outlook) =
        facts(all.collect(), module, &program.hook_functions(), &program.signatures, globals, program.layouts());
    let lists: Vec<_> = bodies.iter().map(|body| (body.number, &body.before, &body.f)).collect();
    let lists = Lists::new(program, &lists);
    let identity_maps = identity_maps(program.layouts(), &program.hooks);
    let (text_maps, int_dicts) = scalar_maps(program.layouts());
    let mut constants = Constants {
        program,
        source,
        objects: Objects::new(program.layouts().to_vec()),
        fresh: Fresh::default(),
        functions: String::new(),
        out: String::new(),
        known: HashMap::new(),
        lines: HashMap::new(),
        count: 0,
        notes: vec![],
        noted: HashMap::new(),
        lists,
        identity_maps,
        text_maps,
        int_dicts,
        needs_map_find_place: vec![],
        needs_map_place_identity: vec![],
        needs_map_find_text: vec![],
        needs_map_place_text: vec![],
        needs_map_find_int: vec![],
        needs_map_place_int: vec![],
    };
    for Body { number: function, before, f: ir, ranges, .. } in &bodies {
        if cfg!(debug_assertions) {
            typhon_ir::verify(ir, &program.signatures, program.layouts());
        }
        let exits = exits(before, ir, &outlook);
        let version = Version::Fast { ranges, exits: &exits };
        Translator::new(program, *function, ir, version, &mut constants).run(&mut functions);
        // Clang removes functions that aren't called.
        if outlook.wide[*function as usize] {
            let (wide, _) = widen(before, &exits, &outlook);
            if cfg!(debug_assertions) {
                typhon_ir::verify(&wide, &program.signatures, program.layouts());
            }
            Translator::new(program, *function, &wide, Version::Wide, &mut constants).run(&mut functions);
        }
    }
    // A copy doesn't ask for further copies, so the list doesn't get longer here.
    for (number, known) in constants.lists.copies.clone().into_iter().enumerate() {
        let body = bodies.iter().find(|body| body.number == known.function);
        let Body { number: function, before, f: ir, ranges, .. } = body.expect("only these are called");
        let exits = exits(before, ir, &outlook);
        let mut copy = Translator::new(program, *function, ir, Version::Fast { ranges, exits: &exits }, &mut constants);
        copy.known = Some((number, known));
        copy.run(&mut functions);
    }
    let layouts = program.packed_layouts();
    let start = match layouts.len() {
        0 => String::from("@typhon_start_without_objects(ptr @start)"),
        size => format!("@typhon_start(ptr @start, ptr {}, i64 {size})", constants.bytes(&layouts)),
    };
    let mut out = START.replace("@MODULE", &format!("@f{}", program.module())).replace("@START", &start);
    out = out.replace("@RUNTIME ", RUNTIME).replace("@OWN", OWN).replace("@PERSONALITY", &format!("@{PERSONALITY}"));
    out = out.replace("@HOOKS", &hooks(program, &outlook, &mut functions));
    if doubts() {
        out += DOUBTS;
    }
    for &routine in Routine::ALL {
        let asks = routine.asks() && !program.hooks.is_empty();
        let mut params: String = routine.params().iter().map(|&ty| format!(", {}", name(ty))).collect();
        // Zeroing the payload never saves the object. Later calls cannot use it to move a private list's items.
        if routine == Routine::Clean {
            params += " nocapture";
        }
        if routine.notes_place() {
            params += ", ptr";
        }
        let pure = match routine {
            _ if asks => "",
            _ if routine.only_computes() => " memory(none) willreturn",
            // The items of a list are in another place than the list, while a text contains its
            // characters.
            _ if routine.only_reads() && routine.params().contains(&Type::Object) => " memory(read) willreturn",
            // Some of these remember where the last character was. That isn't said here, because
            // compiled code only reads it with a volatile load, which nothing can replace.
            _ if routine.only_reads() => " memory(argmem: read) willreturn",
            _ => "",
        };
        // Code for large numbers shouldn't take registers from the rest.
        let is_rare =
            matches!(routine, Routine::ListGrow) || routine.notes_place() || format!("{routine:?}").starts_with("Word");
        let pure = if is_rare { " cold" } else { pure };
        let is_new = matches!(routine, Routine::New | Routine::NewEmpty | Routine::ListNew | Routine::MapNew);
        let returns = format!("{}{}", if is_new { "noalias " } else { "" }, name(routine.returns()));
        let _ = writeln!(
            out,
            "declare {RUNTIME}{returns} @typhon_{routine:?}(ptr{params}){}{pure}",
            if asks { "" } else { " nounwind" }
        );
    }
    for (index, &ty) in program.globals.iter().enumerate() {
        let _ = writeln!(out, "@g{index} = internal global {} {}", name(ty), zero(ty));
    }
    emit_map_helpers(&mut constants, &mut functions);
    let register = if cfg!(target_arch = "aarch64") { "sp" } else { "rsp" };
    out = out + "\n" + &constants.out + "\n" + &constants.functions + &functions + END;
    let _ = writeln!(out, "attributes #0 = {{ {FOLLOWED} }}\n!2 = !{{!\"{register}\"}}");
    for (index, note) in constants.notes.iter().enumerate() {
        let number = FIRST_NOTE + 2 * index;
        let _ = match *note {
            // Each needs a note of its own, so it refers to itself.
            Note::Loop(..) => writeln!(out, "!{number} = distinct !{{!{number}, !3}}"),
            Note::Memory(place) => {
                writeln!(out, "!{number} = !{{!{0}, !{0}, i64 0}}\n!{0} = !{{!\"{place}\", !4}}", number + 1)
            }
        };
    }
    out
}

/// Tells the runtime about the functions that it can call. It calls them like functions of C.
fn hooks(program: &typhon_lower::Program, outlook: &Outlook, functions: &mut String) -> String {
    let mut calls = String::new();
    for hooked in &program.hooks {
        let number = hooked.function;
        let signature = &program.signatures[number as usize];
        let returns = signature.returns.expect("every question has an answer");
        let args = if signature.params.len() == 1 { "ptr %a" } else { "ptr %a, ptr %b" };
        let result = match returns {
            Type::Bool => "zext i1 %answer to i64",
            Type::Int => "add i64 %answer, 0",
            _ => "ptrtoint ptr %answer to i64",
        };
        let returns = name(returns);
        let _ = write!(
            functions,
            "define internal {RUNTIME}i64 @h{number}(ptr %a, ptr %b) #0 {{\n{}  %answer = call {OWN} {returns} \
             @f{number}({args})\n  %result = {result}\n  ret i64 %result\n}}\n\n",
            if outlook.looks[number as usize] {
                careful_hook(number, returns, &signature.params, result)
            } else {
                String::new()
            },
        );
        for shape in &hooked.shapes {
            let _ = writeln!(
                calls,
                "  call {RUNTIME}void @typhon_hook(i64 {shape}, i64 {}, ptr @h{number})",
                hooked.hook as u8
            );
        }
    }
    calls
}

/// The start of such a function if it can't run in its fast version while objects have large
/// numbers.
fn careful_hook(number: u32, returns: &str, params: &[Type], result: &str) -> String {
    let result = result.replace("%answer", "%other");
    let mut code = format!(
        "  %large = load i64, ptr getelementptr (i8, ptr @typhon_context, i64 {LARGE})\n  \
         %none = icmp eq i64 %large, 0\n  br i1 %none, label %fast, label %wide\nwide:\n"
    );
    for (index, param) in ["%a", "%b"].iter().take(params.len()).enumerate() {
        let _ = writeln!(code, "  store ptr {param}, ptr {}", taken(index));
    }
    code + &format!(
        "  %other = call {OWN} {returns} @w{number}(i64 {})\n  %found = {result}\n  ret i64 %found\nfast:\n",
        typhon_ir::START
    )
}

pub fn name(ty: Type) -> &'static str {
    match ty {
        Type::Int | Type::Word => "i64",
        Type::Float => "double",
        Type::Bool => "i1",
        Type::Ref(_) | Type::Address => "ptr",
        Type::Nothing => "void",
        Type::Byte => unreachable!("only items look like that"),
        Type::Value(_) => unreachable!("`split` takes these apart"),
    }
}

fn zero(ty: Type) -> &'static str {
    match ty {
        Type::Float => "0.0",
        Type::Bool => "false",
        Type::Ref(_) | Type::Address => "null",
        _ => "0",
    }
}

/// The constants of the module, each of them only once.
pub struct Constants<'p> {
    program: &'p typhon_lower::Program<'p, 'p>,
    source: &'p Source,
    /// What the runtime will know about the program's objects.
    pub objects: Objects,
    pub fresh: Fresh,
    /// The functions that aren't part of the program.
    pub functions: String,
    out: String,
    known: HashMap<String, u32>,
    /// The lines of code in tracebacks: what is before the code, and where it is in the source.
    lines: HashMap<(String, usize, usize), String>,
    count: u32,
    notes: Vec<Note>,
    noted: HashMap<Note, usize>,
    pub lists: Lists,
    /// For each map shape whose keys use pure identity equality (`Places`), `Some((entry_size, is_dict))`.
    pub identity_maps: Vec<Option<(usize, bool)>>,
    /// For each map shape with `Type::Text` keys, `Some((entry_size, is_dict))`.
    pub text_maps: Vec<Option<(usize, bool)>>,
    /// For each `Layout::Dict(Type::Int, _)` shape (never exact), `Some(entry_size)`.
    pub int_dicts: Vec<Option<usize>>,
    /// Entry sizes for which `@map_find_place_{size}` is needed.
    pub needs_map_find_place: Vec<usize>,
    /// `(entry_size, is_dict)` pairs for which `@map_place_identity_{size}_{dict}` is needed.
    pub needs_map_place_identity: Vec<(usize, bool)>,
    /// Entry sizes for which `@map_find_text_{size}` is needed.
    pub needs_map_find_text: Vec<usize>,
    /// `(entry_size, is_dict)` pairs for which `@map_place_text_{size}_{dict}` is needed.
    pub needs_map_place_text: Vec<(usize, bool)>,
    /// Entry sizes for which `@map_find_int_{size}` is needed.
    pub needs_map_find_int: Vec<usize>,
    /// Entry sizes for which `@map_place_int_{size}` is needed (dicts only).
    pub needs_map_place_int: Vec<usize>,
}

/// A fact for LLVM's optimizer.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Note {
    /// The loop with this header in this function must not be unrolled.
    Loop(u32, u32),
    /// A kind of memory, see [`typhon_ir::place::place`].
    Memory(u32),
}

impl Constants<'_> {
    /// The number of a note that tells LLVM not to unroll a loop.
    pub fn loop_note(&mut self, function: u32, header: Block) -> usize {
        self.note(Note::Loop(function, header.0))
    }

    /// The number of a note that says which kind of memory is read or written.
    pub fn memory_note(&mut self, place: u32) -> usize {
        self.note(Note::Memory(place))
    }

    fn note(&mut self, note: Note) -> usize {
        let next = self.notes.len();
        let index = *self.noted.entry(note).or_insert(next);
        if index == next {
            self.notes.push(note);
        }
        FIRST_NOTE + 2 * index
    }

    /// The name of a constant with this value.
    fn constant(&mut self, value: String) -> String {
        self.data("constant", value)
    }

    fn data(&mut self, kind: &str, value: String) -> String {
        let number = *self.known.entry(value).or_insert_with_key(|value| {
            self.count += 1;
            let _ = writeln!(self.out, "@c{} = private unnamed_addr {kind} {value}", self.count);
            self.count
        });
        format!("@c{number}")
    }

    /// Bytes to print.
    pub fn bytes(&mut self, bytes: &[u8]) -> String {
        self.constant(format!("[{} x i8] {}", bytes.len(), quoted(bytes)))
    }

    /// A text as an object that always exists.
    pub fn literal(&mut self, text: &str) -> String {
        let bytes = layout::literal(text);
        let (header, bytes) = bytes.split_at(layout::BYTES as usize);
        let [header, sizes, length] =
            [0, 8, 16].map(|at| i64::from_le_bytes(*header[at..].first_chunk().unwrap_or(&[0; 8])));
        let kind = format!("{{ i64, i64, i64, [{} x i8] }}", bytes.len());
        let value =
            format!("{kind} {{ i64 {header}, i64 {sizes}, i64 {length}, [{} x i8] {} }}", bytes.len(), quoted(bytes));
        // LLVM reads a constant at compile time, even through the barriers around measured code.
        self.data(if self.program.is_measuring() { "global" } else { "constant" }, value)
    }

    pub fn whole(&mut self, shape: typhon_ir::Shape) -> String {
        self.constant(format!("i64 {}", layout::whole(shape)))
    }

    /// The items of a list that is written out in the code.
    pub fn table(&mut self, bytes: &[u8]) -> String {
        let (parts, []) = bytes.as_chunks() else { return self.bytes(bytes) };
        let parts: Vec<String> = parts.iter().map(|&part| format!("i64 {}", i64::from_le_bytes(part))).collect();
        self.constant(format!("[{} x i64] [{}]", parts.len(), parts.join(", ")))
    }

    /// A size, and then the bytes.
    fn text(&mut self, text: &str) -> String {
        self.constant(format!(
            "{{ i64, [{0} x i8] }} {{ i64 {0}, [{0} x i8] {1} }}",
            text.len(),
            quoted(text.as_bytes())
        ))
    }

    /// A place for a traceback, see `Place` in the runtime. Those in the same line share its text.
    fn entry(&mut self, function: u32, span: Span) -> String {
        let imported = &self.program.tree.imported;
        let all = shown(self.source, &str::to_string, imported, self.program.name(function), span);
        let mut parts = vec![];
        for Shown { before, code, marks } in all {
            let line = (before, code.as_ptr() as usize, code.len());
            let text = match self.lines.get(&line) {
                Some(text) => text.clone(),
                None => {
                    let text = self.text(&format!("{}{code}\n", line.0));
                    self.lines.insert(line, text.clone());
                    text
                }
            };
            parts.push(format!("{{ ptr, i64 }} {{ ptr {text}, i64 {} }}", marks.0));
        }
        let kind = format!("[{} x {{ ptr, i64 }}]", parts.len());
        self.constant(format!("{{ i64, {kind} }} {{ i64 {}, {kind} [{}] }}", parts.len(), parts.join(", ")))
    }

    /// The places that an operation adds to a traceback.
    pub fn entries(&mut self, f: &Function, v: Val) -> String {
        let mut list = String::new();
        let mut count = 1;
        for (function, span) in f.trace(v) {
            let _ = write!(list, "ptr {}, ", self.entry(function, span));
            count += 1;
        }
        self.constant(format!("[{count} x ptr] [{list}ptr null]"))
    }

    /// Where the program can stop, and why. Without a failure, the last routine has noted why.
    pub fn site(&mut self, f: &Function, v: Option<Val>, failure: Option<Failure>, message: Option<u32>) -> String {
        // An exception that already passed this place has noted it.
        let entries = match v.filter(|_| failure != Some(Failure::Passed)) {
            Some(v) => self.entries(f, v),
            None => self.constant("[1 x ptr] [ptr null]".into()),
        };
        let message = message.map_or("null".into(), |text| self.text(&f.texts[text as usize]));
        let failure = failure.map_or(0, |failure| failure as u8 + 1);
        self.constant(format!("{{ ptr, ptr, i64 }} {{ ptr {entries}, ptr {message}, i64 {failure} }}"))
    }
}

fn quoted(bytes: &[u8]) -> String {
    let mut out = String::from("c\"");
    for &byte in bytes {
        match byte {
            b' '..=b'~' if byte != b'"' && byte != b'\\' => out.push(byte as char),
            _ => drop(write!(out, "\\{byte:02X}")),
        }
    }
    out + "\""
}
