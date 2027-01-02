//! Making and freeing objects without the runtime.
//!
//! Most objects get the memory of one that went away. A few instructions take it from the free
//! pieces of the right size or put it back there, because the class says what the size is and what
//! else the object owns. There is one function for each. Everything else is left to the runtime: an
//! object with a mark, one of another class, the last owner of a list, and memory that was never
//! used.
//!
//! LLVM may repeat the code that lets go of an object inside of loops. But making one stays a
//! call: only its result is known to be apart from all other objects, and a loop that changes the
//! object can keep it in registers because of that.

use crate::module::{Constants, OWN, RUNTIME, name};
use std::fmt::Write;
use typhon_ir::layout::{self, BYTES, FOREVER, Layout, NOTED, OWNERS, ROOM};
use typhon_ir::{Routine, Shape, Type, place};
use typhon_runtime::{LARGE, LARGEST_PIECE, LAST_TEXT, PIECE, WANTS_SEARCH, free_pieces};

/// Accesses to memory before this and after it stay apart. An object can start where another one
/// was, and LLVM takes the attributes of different classes for different places.
const BARRIER: &str = "call void asm sideeffect \"\", \"r\"(ptr %o) nounwind memory(argmem: readwrite)";

/// The functions that a module has for this, by the number of the shape.
#[derive(Default)]
pub struct Fresh {
    makes: Vec<u16>,
    frees: Vec<u16>,
    words: Vec<Routine>,
}

impl Constants<'_> {
    /// The function that makes an object of this shape.
    pub fn maker(&mut self, number: u16) -> Option<String> {
        let pieces = self.objects.shapes().get(number as usize)?.pieces()?;
        if !self.fresh.makes.contains(&number) {
            self.fresh.makes.push(number);
            let shape = &self.objects.shapes()[number as usize];
            // The runtime looks for circles before it makes another object that can be in one.
            let test = match shape.in_circle {
                true => format!(
                    "%none = icmp eq ptr %first, null\n  %wants = load i64, ptr {}\n  \
                     %search = icmp ne i64 %wants, 0\n  %asks = or i1 %none, %search",
                    context(WANTS_SEARCH)
                ),
                false => "%asks = icmp eq ptr %first, null".into(),
            };
            let _ = write!(
                self.functions,
                "define internal {OWN} noalias align 16 dereferenceable({size}) ptr @new{number}() noinline #0 {{
  %first = load ptr, ptr {pieces}
  {test}
  br i1 %asks, label %slow, label %fresh{number}, !prof !0
fresh{number}:
  %next = load ptr, ptr %first
  store ptr %next, ptr {pieces}
  store i64 {header}, ptr %first
  ret ptr %first
slow:
  %new = call {RUNTIME}ptr @typhon_New(ptr @typhon_context, i64 {number}) cold
  ret ptr %new
}}

",
                size = shape.bytes,
                pieces = context(pieces),
                header = header(number),
            );
        }
        Some(format!("@new{number}"))
    }

    /// The function that takes an owner from an object of this type, or from `None`. If something
    /// of the program `acts` when objects go away, the runtime has to end them. Then only one that
    /// has other owners, which `is_placed` makes likely, saves a call.
    pub fn loser(&mut self, ty: Type, is_placed: bool, acts: bool) -> Option<String> {
        let Type::Ref(Shape(number)) = ty else { return None };
        let shape = self.objects.shapes().get(number as usize)?;
        let (is_text, in_circle) = (matches!(shape.layout, Layout::Text), shape.in_circle);
        // Objects of a mixed type have the shapes of others, and one without attributes is a part
        // of the program.
        let is_constant = !is_text && shape.bytes == layout::FIELDS as usize;
        if is_constant || matches!(shape.layout, Layout::Union(..)) {
            return None;
        }
        let pieces = shape.pieces().filter(|_| !acts);
        if pieces.is_none() && !is_text && !is_placed {
            return None;
        }
        if !self.fresh.frees.contains(&number) {
            self.fresh.frees.push(number);
            let note = self.memory_note(place::HEADER);
            if is_text {
                self.functions += &text_loser(note);
                return Some("@drop0".into());
            }
            // An object that can be in a circle is noted when it loses an owner but not the last.
            let others = (header(number) - 1) | if in_circle { NOTED as i64 } else { 0 };
            let (last, dead) = match pieces {
                Some(pieces) => (
                    format!(
                        "%last = icmp eq i64 %header, {}\n  br i1 %last, label %dead{number}, label %more",
                        header(number)
                    ),
                    self.dead(number, pieces),
                ),
                None => ("br label %more".into(), String::new()),
            };
            let _ = write!(
                self.functions,
                "define internal {OWN} void @drop{number}(ptr %o) #0 {{
  %none = icmp eq ptr %o, null
  br i1 %none, label %done, label %some
some:
  %header = load i64, ptr %o, !tbaa !{note}
  {last}
more:
  %owners = xor i64 %header, {others}
  %rest = add i64 %owners, -2
  %stays = icmp ult i64 %rest, {most}
  br i1 %stays, label %stays{number}, label %other
stays{number}:
  %less = add i64 %header, -1
  store i64 %less, ptr %o, !tbaa !{note}
  br label %done
{dead}other:
  call {RUNTIME}void @typhon_Drop(ptr @typhon_context, ptr %o)
  br label %done
done:
  ret void
}}

",
                most = OWNERS - 1,
            );
        }
        Some(format!("@drop{number}"))
    }

    /// The header of an object of this type that is freed without the runtime when it loses an
    /// owner.
    pub fn header_of_last(&self, ty: Type) -> Option<i64> {
        let Type::Ref(Shape(number)) = ty else { return None };
        let shape = self.objects.shapes().get(number as usize)?;
        let is_plain = !matches!(shape.layout, Layout::Text | Layout::Union(..));
        (is_plain && shape.pieces().is_some()).then(|| header(number))
    }

    /// The code that takes an object apart and gives its memory back.
    fn dead(&mut self, number: u16, pieces: usize) -> String {
        let mut code = format!("dead{number}:\n");
        let links = &self.objects.shapes()[number as usize].links;
        for (at, shape, in_circle) in links.iter().map(|l| (l.at, l.shape, l.in_circle)).collect::<Vec<_>>() {
            let _ = writeln!(code, "  %at{at} = getelementptr i8, ptr %o, i64 {at}\n  %in{at} = load ptr, ptr %at{at}");
            // A long chain would use up the stack.
            let loser = if in_circle { None } else { self.loser(Type::Ref(Shape(shape as u16)), false, false) };
            code += &match loser {
                Some(loser) => format!("  call {OWN} void {loser}(ptr %in{at})\n"),
                None => format!(
                    "  %none{at} = icmp eq ptr %in{at}, null\n  br i1 %none{at}, label %after{at}, label %some{at}\n\
                     some{at}:\n  call {RUNTIME}void @typhon_Drop(ptr @typhon_context, ptr %in{at})\n  \
                     br label %after{at}\nafter{at}:\n"
                ),
            };
        }
        let pieces = context(pieces);
        let _ = write!(
            code,
            "  {BARRIER}
  %next = load ptr, ptr {pieces}
  store ptr %next, ptr %o
  store ptr %o, ptr {pieces}
  br label %done
"
        );
        code
    }

    /// A shared helper for a word routine that rarely needs the runtime. Wide functions call this
    /// instead of repeating the small-word check and fallback branch at every operation.
    pub fn word(&mut self, which: Routine) -> Option<String> {
        let body = word_body(which)?;
        if !self.fresh.words.contains(&which) {
            self.fresh.words.push(which);
            let names = ["%a", "%b"];
            let params: Vec<String> =
                which.params().iter().zip(names).map(|(&ty, n)| format!("{} {n}", name(ty))).collect();
            let _ = write!(
                self.functions,
                "define internal {OWN} {} @word_{which:?}({}) cold noinline #0 {{\n{body}}}\n\n",
                name(which.returns()),
                params.join(", "),
            );
        }
        Some(format!("@word_{which:?}"))
    }
}

/// The same function for a text, whose only mark says that it is a part of the program.
fn text_loser(note: usize) -> String {
    format!(
        "define internal {OWN} void @drop0(ptr %o) #0 {{
  %none = icmp eq ptr %o, null
  br i1 %none, label %done, label %some
some:
  %header = load i64, ptr %o, !tbaa !{note}
  %less = add i64 %header, -1
  %last = icmp eq i64 %less, 0
  br i1 %last, label %dead0, label %more
more:
  %mark = and i64 %header, {FOREVER}
  %stays = icmp eq i64 %mark, 0
  br i1 %stays, label %stays0, label %done
stays0:
  store i64 %less, ptr %o, !tbaa !{note}
  br label %done
dead0:
  call {OWN} void @end_text(ptr %o)
  br label %done
done:
  ret void
}}

{}",
        end_text()
    )
}

/// Gives back the memory of a text. Its size is only known when the program runs, and the runtime
/// can remember where its characters are. That is too much code to repeat it everywhere.
fn end_text() -> String {
    let pieces = context(free_pieces(0).expect("this is small"));
    format!(
        "define internal {OWN} void @end_text(ptr %o) noinline #0 {{
  {BARRIER}
  %known = load volatile ptr, ptr {known}
  %is_known = icmp eq ptr %known, %o
  %at = getelementptr i8, ptr %o, i64 {ROOM}
  %room = load i32, ptr %at
  %is_large = icmp ugt i32 %room, {most}
  %asks = or i1 %is_known, %is_large
  br i1 %asks, label %rare, label %small, !prof !0
small:
  %size = add nuw nsw i32 %room, {round}
  %index = lshr i32 %size, {shift}
  %pieces = getelementptr ptr, ptr {pieces}, i32 %index
  %next = load ptr, ptr %pieces
  store ptr %next, ptr %o
  store ptr %o, ptr %pieces
  ret void
rare:
  call {RUNTIME}void @typhon_Drop(ptr @typhon_context, ptr %o)
  ret void
}}

",
        known = context(LAST_TEXT),
        most = LARGEST_PIECE - BYTES as usize,
        round = BYTES as usize + PIECE - 1,
        shift = PIECE.ilog2(),
    )
}

/// The header of an object with a single owner and without any marks.
fn header(shape: u16) -> i64 {
    i64::from(shape) << layout::SHAPE | 1
}

fn context(offset: usize) -> String {
    format!("getelementptr (i8, ptr @typhon_context, i64 {offset})")
}

/// The body of a shared helper for a word routine that never fails.
fn word_body(which: Routine) -> Option<String> {
    let names = ["%a", "%b"];
    let args: String = which.params().iter().zip(names).map(|(&ty, n)| format!(", {} {n}", name(ty))).collect();
    let returns = name(which.returns());
    let mut code = String::new();
    let (test, fast) = match which {
        Routine::WordAdd | Routine::WordSub | Routine::WordAnd | Routine::WordOr | Routine::WordXor => {
            let op = match which {
                Routine::WordAdd => "add",
                Routine::WordSub => "sub",
                Routine::WordAnd => "and",
                Routine::WordOr => "or",
                _ => "xor",
            };
            let _ = writeln!(code, "  %r = {op} i64 %a, %b");
            code += &small_test(&["%a", "%b", "%r"]);
            ("%small", Some("%r"))
        }
        Routine::WordMul => {
            code += "  %both = call { i64, i1 } @llvm.smul.with.overflow.i64(i64 %a, i64 %b)\n\
                     \x20 %over = extractvalue { i64, i1 } %both, 1\n\
                     \x20 %r = extractvalue { i64, i1 } %both, 0\n";
            code += &small_test(&["%a", "%b", "%r"]);
            code += "  %fits = xor i1 %over, true\n  %ok = and i1 %small, %fits\n";
            ("%ok", Some("%r"))
        }
        Routine::WordCompare => {
            code += "  %r = sub i64 %a, %b\n";
            code += &small_test(&["%a", "%b"]);
            ("%small", Some("%r"))
        }
        Routine::WordNew | Routine::WordInto | Routine::WordAnswer => {
            code += &small_test(&["%a"]);
            ("%small", Some("%a"))
        }
        Routine::WordGive => {
            let _ = writeln!(code, "  %large = load i64, ptr {}", context(LARGE));
            code += &small_test(&["%a", "%large"]);
            ("%small", Some("%a"))
        }
        Routine::WordLoad
        | Routine::WordStore
        | Routine::WordGet
        | Routine::WordSet
        | Routine::WordExtra
        | Routine::WordMore => {
            code += &small_test(&["%b"]);
            ("%small", Some("%b"))
        }
        Routine::WordKeep | Routine::WordDrop => {
            code += &small_test(&["%a"]);
            ("%small", None)
        }
        _ => return None,
    };
    let _ = match fast {
        Some(fast) => write!(
            code,
            "  br i1 {test}, label %fast, label %slow, !prof !1\n\
             fast:\n  ret {returns} {fast}\n\
             slow:\n  %s = call {RUNTIME}{returns} @typhon_{which:?}(ptr @typhon_context{args}) cold\n  ret {returns} %s\n"
        ),
        None => write!(
            code,
            "  br i1 {test}, label %fast, label %slow, !prof !1\n\
             fast:\n  ret void\n\
             slow:\n  call {RUNTIME}void @typhon_{which:?}(ptr @typhon_context{args}) cold\n  ret void\n"
        ),
    };
    Some(code)
}

/// Tests whether every word in `words` is a small inline integer (`%small`).
fn small_test(words: &[&str]) -> String {
    let offset = 1i64 << 62;
    let mut code = String::new();
    let mut all = String::new();
    for (index, word) in words.iter().enumerate() {
        let _ = writeln!(code, "  %m{index} = add i64 {word}, {offset}");
        if index == 0 {
            all = "%m0".into();
        } else {
            let _ = writeln!(code, "  %o{index} = or i64 {all}, %m{index}");
            all = format!("%o{index}");
        }
    }
    let _ = writeln!(code, "  %small = icmp sge i64 {all}, 0");
    code
}
