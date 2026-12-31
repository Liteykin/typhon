//! The data that compiled code and the runtime share while a program runs.

use crate::ends::Ends;
use crate::errors::{Errors, Told};
use crate::files::Files;
use crate::heap::Heap;
use crate::hooks::Hooks;
use crate::json::Unfinished;
use crate::large::Larges;
use crate::memos::Memo;
use crate::objects::{self, Objects, Ref};
#[cfg(unix)]
use crate::os::shared::Shared;
use crate::slots::Slots;
use crate::text::{Outer, Position, Text, Texts};
use crate::word::{self, Word};
use crate::{exports, os, patterns, text};
use alloc::{boxed::Box, format, string::String, vec, vec::Vec};
use core::mem::offset_of;
use typhon_abi::{
    Failure, Layout, Routine,
    layout::{MOST_PARTS, MOST_TAKEN},
};

const ROUTINES: usize = Routine::ALL.len();
/// Output is collected up to this size.
const BUFFER: usize = 1 << 16;
/// The value of `settled` after text was written earlier than CPython would have written it.
const UNKNOWN: usize = usize::MAX;
/// CPython certainly keeps less text than this until something flushes it.
const KEPT: usize = 8192;
/// The most bytes that a single number can take, with room for writing in steps of eight.
const SPARE: usize = 64;

#[repr(C, align(16))]
pub struct Context {
    /// The stack pointer of the compiler, for going back to it.
    pub(crate) home: usize,
    /// A [`Failure`] plus one, set by the routine that was called last. 0 means success.
    failed: u64,
    /// The address of [`crate::machine::enter_wide`].
    pub(crate) enter: usize,
    /// The address of [`crate::machine::hand_over`].
    pub(crate) hand_over: usize,
    /// The address of the only object of each shape that has no parts, for code that was compiled
    /// one function at a time.
    pub(crate) wholes: usize,
    routines: [usize; ROUTINES],
    /// The program's own limit for the digits of an int as a text, or 0.
    pub(crate) digits: usize,
    /// The further parts of a function's result.
    extra: [u64; MOST_PARTS],
    /// The point where a wide version goes on, and the values that it is called with.
    point: u64,
    taken: [u64; MOST_TAKEN + 1],
    /// Isn't 0 while objects have large numbers, and is never a small word then. See
    /// [`crate::large`].
    pub(crate) large: u64,
    /// Isn't 0 when it is time to search for objects that only own each other.
    pub(crate) wants_search: u64,
    pub(crate) heap: Heap,
    /// The last place that was looked up in a text that isn't only ASCII.
    pub(crate) position: Position,
    /// A result that needs more than 64 bits, if there is one. See [`word::answer`].
    pub(crate) result: Word,
    pub(crate) has_result: bool,
    pub(crate) larges: Option<Box<Larges>>,
    /// The module variables whose values need more than 64 bits, or null.
    globals: *mut Vec<Word>,
    pub(crate) objects: Option<Box<Objects>>,
    /// The message of a failure, if it depends on the values.
    message: Option<Message>,
    /// What `repr` shows inside of the parentheses for an exception with that message, if the
    /// message doesn't say it.
    pub(crate) arguments: Option<Box<str>>,
    /// What a traceback says below everything else, which is one of the program's constants.
    last_line: Option<Text>,
    /// Data that only programs with texts need.
    texts: Option<Box<Texts>>,
    /// The index in the buffer where a captured text starts, plus one, or 0.
    capture: usize,
    /// Mixed into the hashes of dictionaries and sets. 0 before the first use.
    seed: u64,
    /// The hooks that answer questions about objects, if the program has any.
    pub(crate) hooks: Option<Box<Hooks>>,
    pub(crate) errors: Option<Box<Errors>>,
    /// The number of objects that still have something to do before they go away.
    pub(crate) held: i64,
    /// Data that only programs need whose classes have a `__del__`.
    pub(crate) ends: Option<Box<Ends>>,
    pub(crate) files: Option<Box<Files>>,
    /// Memory for matching patterns, kept to use it again.
    pub(crate) tries: Option<Box<patterns::Tries>>,
    /// JSON that isn't written completely.
    pub(crate) unfinished: Option<Box<Unfinished>>,
    pub(crate) memos: Option<Box<Slots<Memo>>>,
    #[cfg(unix)]
    pub(crate) shared: Option<Box<Slots<Shared>>>,
    size: usize,
    /// The size of the output that a flush of CPython's text layer would leave alone, because it
    /// consists of bytes, or [`UNKNOWN`]. Raw bytes are written before the text after it.
    settled: usize,
    pub(crate) interactive: bool,
    buffer: [u8; BUFFER + SPARE],
}

/// The offset of `failed` in the context.
pub const FAILED: usize = offset_of!(Context, failed);
/// The offset of the function that finds a wide version.
pub const ENTER: usize = offset_of!(Context, enter);
/// The offset of the function that passes on a large result.
pub const HAND_OVER: usize = offset_of!(Context, hand_over);
/// The offset of the address of the objects without parts, 8 bytes for each shape.
pub const WHOLES: usize = offset_of!(Context, wholes);
/// The offset of the values that a wide version is called with.
pub const TAKEN: usize = offset_of!(Context, taken);
/// The offset of the point where a wide version starts.
pub const POINT: usize = offset_of!(Context, point);
/// The offset of the number that isn't 0 while objects have large numbers.
pub const LARGE: usize = offset_of!(Context, large);
/// The offset of the number that isn't 0 when the next object that can be in a circle has to come
/// from [`Routine::New`].
pub const WANTS_SEARCH: usize = offset_of!(Context, wants_search);
/// The offset of the address of the text whose characters were looked at last.
pub const LAST_TEXT: usize = offset_of!(Context, position);
/// The offset of the further parts of a result.
pub const EXTRA: usize = offset_of!(Context, extra);
/// The offset of the program's module variables, 8 bytes each.
pub const GLOBALS: usize = size_of::<Context>();

/// The offset of the address of the first free piece of memory for objects of this size, which
/// starts with the address of the next one. There are none for large objects.
pub fn free_pieces(size: usize) -> Option<usize> {
    Some(offset_of!(Context, heap) + Heap::place_of_free(size)?)
}

/// The offset of the address of a routine.
pub fn routine(routine: Routine) -> usize {
    offset_of!(Context, routines) + 8 * routine as usize
}

/// Writes the message for a failure that is about a text and a number.
pub(crate) type Say = fn(&mut Context, Text, i64) -> String;

enum Message {
    Text(Box<str>),
    /// This owns the text.
    Later(Say, Ref, i64),
}

impl<T: Into<Box<str>>> From<T> for Message {
    fn from(text: T) -> Message {
        Message::Text(text.into())
    }
}

/// This needs a lot of the stack, and nobody should make room for that each time.
#[cold]
#[inline(never)]
fn new_texts() -> Box<Texts> {
    Box::default()
}

impl Context {
    pub(crate) const fn new() -> Context {
        Context {
            home: 0,
            failed: 0,
            enter: 0,
            hand_over: 0,
            wholes: 0,
            digits: 0,
            routines: [0; ROUTINES],
            extra: [0; MOST_PARTS],
            taken: [0; MOST_TAKEN + 1],
            point: 0,
            large: 0,
            wants_search: 0,
            heap: Heap::new(),
            position: Position::NONE,
            result: Word::ZERO,
            has_result: false,
            larges: None,
            globals: core::ptr::null_mut(),
            objects: None,
            message: None,
            arguments: None,
            last_line: None,
            texts: None,
            capture: 0,
            hooks: None,
            errors: None,
            held: 0,
            ends: None,
            files: None,
            tries: None,
            unfinished: None,
            memos: None,
            #[cfg(unix)]
            shared: None,
            size: 0,
            seed: 0,
            settled: 0,
            interactive: false,
            buffer: [0; BUFFER + SPARE],
        }
    }

    /// Prepares a context in zeroed memory, for a program with these objects.
    pub(crate) fn prepare(&mut self, layouts: &[u8]) {
        if !layouts.is_empty() {
            let layouts = Layout::unpack(layouts).expect("the compiler packed them");
            self.objects = Some(Box::new(Objects::new(layouts)));
        }
        self.prepare_output();
    }

    /// All that there is to prepare for a program without objects.
    pub(crate) fn prepare_output(&mut self) {
        (0..3).for_each(os::use_bytes);
        self.interactive = os::is_terminal(1);
    }

    /// Stores the addresses of all routines, for code that looks them up here. LLVM's code calls
    /// them by name, so a finished program only contains those that it uses.
    pub(crate) fn fill_in_routines(&mut self) {
        for (slot, &routine) in self.routines.iter_mut().zip(Routine::ALL) {
            *slot = exports::address(routine);
        }
    }

    /// The module variables whose values need more than 64 bits, by their number.
    pub(crate) fn globals(&mut self) -> &mut Vec<Word> {
        if self.globals.is_null() {
            self.globals = Box::into_raw(Box::default());
        }
        // SAFETY: only this function sets the pointer.
        unsafe { &mut *self.globals }
    }

    /// The number of allocations that are left after a program has ended normally, without those of
    /// its variables. It should be 0.
    pub(crate) fn leaks(&mut self, variables: &[usize]) -> usize {
        for value in core::mem::take(self.globals()) {
            word::drop(self, value);
        }
        for &value in variables {
            if self.heap.has(value) {
                // SAFETY: something in use has this address, and a variable only has those of objects.
                objects::drop(self, unsafe { Ref::at(value) });
            }
        }
        if self.objects.is_some() {
            objects::collect(self);
        }
        self.heap.used()
    }

    /// Stores the arguments for a function of the program that is called in its wide version.
    pub(crate) fn take(&mut self, args: [usize; 2]) {
        self.taken[..2].copy_from_slice(&args.map(|arg| arg as u64));
    }

    /// Keeps the result of a function whose caller goes on in its wide version.
    pub(crate) fn hand_on(&mut self, result: i64) {
        self.taken[MOST_TAKEN] = result as u64;
    }

    /// Stores further parts of a result where compiled code reads them.
    pub(crate) fn give_more(&mut self, parts: [Ref; 2]) {
        self.extra[..2].copy_from_slice(&parts.map(|part| part.address() as u64));
    }

    /// Tells compiled code that the routine that it called has failed.
    pub(crate) fn fail<T: Default>(&mut self, failure: Failure) -> T {
        self.failed = failure as u64 + 1;
        T::default()
    }

    /// The same with a message.
    pub(crate) fn fail_with(&mut self, failure: Failure, message: String) {
        self.message = Some(message.into());
        self.fail(failure)
    }

    /// The same with a message that `say` only writes if it is needed.
    pub(crate) fn fail_about(&mut self, failure: Failure, say: Say, text: Text, number: i64) {
        if self.message.is_some() {
            self.forget_failure();
        }
        self.message = Some(Message::Later(say, text.object().keep(), number));
        self.fail(failure)
    }

    /// The same without a message.
    pub(crate) fn fail_quietly(&mut self, failure: Failure) {
        if self.message.is_some() {
            self.forget_message();
        }
        self.fail(failure)
    }

    #[cold]
    fn forget_message(&mut self) {
        self.forget_failure();
    }

    pub(crate) fn set_message(&mut self, message: &str) {
        self.message = Some(message.into());
    }

    pub(crate) fn take_message(&mut self) -> Option<Box<str>> {
        Some(match self.message.take()? {
            Message::Text(text) => text,
            Message::Later(say, text, number) => {
                let message = say(self, Text::of(text), number).into();
                objects::drop(self, text);
                message
            }
        })
    }

    pub(crate) fn last_line(&self) -> String {
        self.last_line.map_or(String::new(), |line| line.str().into())
    }

    /// Continues as if nothing had failed.
    pub(crate) fn forget_failure(&mut self) {
        self.failed = 0;
        self.arguments = None;
        if let Some(Message::Later(_, text, _)) = self.message.take() {
            objects::drop(self, text);
        }
    }

    /// Runs something else before a failure goes on.
    pub(crate) fn set_failure_aside(&mut self) -> u64 {
        core::mem::take(&mut self.failed)
    }

    pub(crate) fn take_up_failure(&mut self, failed: u64) {
        self.failed = failed;
    }

    /// The exceptions that led to a failure with their messages, the oldest first. If an exception
    /// object is pending, it is the last one.
    pub(crate) fn tell(&mut self) -> Vec<Told> {
        // Methods of the exceptions can stop the program, too.
        let Some(tell) = self.errors.as_mut().and_then(|errors| errors.tell.take()) else { return vec![] };
        tell(self, self.failure() == Some(Failure::Raised))
    }

    pub(crate) fn failure(&self) -> Option<Failure> {
        Failure::ALL.get(usize::try_from(self.failed).ok()?.checked_sub(1)?).copied()
    }

    /// Lets `fill` write up to 40 bytes and return their number. Then adds the text after the
    /// value: up to 7 bytes, with their number in the highest byte.
    #[inline(always)]
    pub(crate) fn print(&mut self, tail: u64, fill: impl FnOnce(&mut [u8; 40]) -> usize) {
        let start = self.size;
        // There is always room, because `written` empties the buffer in time.
        let space: &mut [u8; SPARE] = self.buffer[start..].first_chunk_mut().expect("there is spare room");
        let size = fill(space.first_chunk_mut().expect("it is large enough")).min(40);
        space[size..size + 8].copy_from_slice(&tail.to_le_bytes());
        self.size = start + size + (tail >> 56) as usize;
        self.written(start);
    }

    pub(crate) fn print_bytes(&mut self, mut rest: &[u8]) {
        while !rest.is_empty() {
            let start = self.size;
            let (now, later) = rest.split_at(rest.len().min(BUFFER + SPARE - start));
            self.buffer[start..start + now.len()].copy_from_slice(now);
            self.size += now.len();
            self.written(start);
            rest = later;
        }
    }

    /// Writes the raw bytes of a program, which don't wait for text that wasn't flushed. Fails if
    /// it is unknown which text that is.
    pub(crate) fn print_raw(&mut self, mut rest: &[u8]) -> bool {
        if self.settled == UNKNOWN || self.size - self.settled >= KEPT {
            return false;
        }
        while !rest.is_empty() {
            let (now, later) = rest.split_at(rest.len().min(BUFFER + SPARE - self.size));
            let start = self.settled;
            self.buffer.copy_within(start..self.size, start + now.len());
            self.buffer[start..start + now.len()].copy_from_slice(now);
            (self.size, self.settled, rest) = (self.size + now.len(), start + now.len(), later);
            if self.size > BUFFER || self.interactive && now.contains(&b'\n') {
                // The text stays in the buffer.
                let size = core::mem::replace(&mut self.size, self.settled);
                let text = self.settled..size;
                self.flush();
                self.size = text.len();
                self.buffer.copy_within(text, 0);
            }
        }
        true
    }

    /// Writes to an output that waits, or only writes what it has without any `bytes`.
    pub(crate) fn print_outer(&mut self, level: usize, bytes: &[u8]) {
        let is_early = !self.interactive && !bytes.is_empty();
        let Some(outer) = self.texts().outer.get_mut(level) else { return };
        outer.waiting.extend(bytes);
        if let Some(kept) = &mut outer.kept {
            kept.append(&mut outer.waiting);
        } else if bytes.is_empty() || outer.waiting.len() > BUFFER || !is_early && bytes.contains(&b'\n') {
            if !write_output(&outer.waiting, outer.settled) {
                os::leave(1);
            }
            outer.waiting.clear();
            outer.settled = if is_early { UNKNOWN } else { 0 };
        }
    }

    /// Whether the program sends its output elsewhere.
    pub(crate) fn is_elsewhere(&self) -> bool {
        self.texts.as_ref().is_some_and(|texts| !texts.outer.is_empty())
    }

    /// A terminal gets each line at once. Files and pipes get larger pieces.
    #[inline(always)]
    fn written(&mut self, start: usize) {
        if self.size > BUFFER || self.interactive && self.buffer[start..self.size].contains(&b'\n') {
            self.flush_early();
        }
    }

    /// Writes the buffer, although the program didn't ask for that.
    pub(crate) fn flush_early(&mut self) {
        let is_early = !self.interactive && self.capture == 0 && self.size > self.settled;
        self.flush();
        if is_early {
            self.settled = UNKNOWN;
        }
    }

    /// How many decimal digits an int can have when it becomes a text, or the other way round.
    pub(crate) fn most_digits(&self) -> usize {
        if self.digits == 0 { word::MOST_DIGITS } else { self.digits }
    }

    /// What Python says about an int with too many digits.
    pub(crate) fn about_digits(&self) -> String {
        format!(
            "Exceeds the limit ({} digits) for integer string conversion; \
             use sys.set_int_max_str_digits() to increase the limit",
            self.most_digits()
        )
    }

    /// Fails because an int has too many digits.
    #[cold]
    pub(crate) fn fail_digits<T: Default>(&mut self) -> T {
        let text = self.about_digits();
        self.fail_with(Failure::TooManyDigits, text);
        T::default()
    }

    /// A random number that can't be known outside of the program.
    #[inline(always)]
    pub(crate) fn seed(&mut self) -> u64 {
        if self.seed == 0 {
            self.seed = os::random() | 1;
        }
        self.seed
    }

    /// The same number, once `seed` was called.
    #[inline(always)]
    pub(crate) fn known_seed(&self) -> u64 {
        debug_assert!(self.seed != 0);
        self.seed
    }

    #[inline(always)]
    pub(crate) fn texts(&mut self) -> &mut Texts {
        self.texts.get_or_insert_with(new_texts)
    }

    /// The data for texts, if any was needed so far.
    pub(crate) fn known_texts(&mut self) -> Option<&mut Texts> {
        self.texts.as_deref_mut()
    }

    /// Starts to keep all output for [`Context::captured`].
    pub(crate) fn capture(&mut self) {
        self.capture = self.size + 1;
        if let Some(texts) = self.known_texts() {
            texts.captured.clear();
        }
    }

    /// Ends the capture, and returns its size. See [`Context::captured`].
    pub(crate) fn end_capture(&mut self) -> usize {
        let start = core::mem::take(&mut self.capture) - 1;
        let last = &self.buffer[start..self.size];
        self.size = start;
        match &mut self.texts {
            Some(texts) if !texts.captured.is_empty() => {
                texts.captured.extend(last);
                texts.captured.len()
            }
            _ => last.len(),
        }
    }

    /// The captured output. It stays valid until something else is printed.
    pub(crate) fn captured(&self, size: usize) -> &[u8] {
        match &self.texts {
            Some(texts) if !texts.captured.is_empty() => &texts.captured[..size],
            _ => &self.buffer[self.size..][..size],
        }
    }

    /// Everything that `print` prints.
    pub(crate) fn printed(&mut self, print: impl FnOnce(&mut Context)) -> Vec<u8> {
        self.capture();
        print(self);
        let size = self.end_capture();
        self.captured(size).to_vec()
    }

    /// Puts an incomplete text aside while other code runs, which can make texts, too.
    pub(crate) fn set_aside(&mut self) -> Option<Vec<u8>> {
        if self.capture == 0 {
            return None;
        }
        self.flush();
        self.capture = 0;
        Some(core::mem::take(&mut self.texts().captured))
    }

    /// Continues with that text.
    pub(crate) fn take_up(&mut self, kept: Option<Vec<u8>>) {
        if let Some(kept) = kept {
            self.capture = self.size + 1;
            self.texts().captured = kept;
        }
    }

    /// Throws away a text that will never be complete.
    pub(crate) fn drop_capture(&mut self) {
        if self.capture > 0 {
            self.size = core::mem::take(&mut self.capture) - 1;
        }
    }

    pub(crate) fn is_capturing(&self) -> bool {
        self.capture > 0
    }

    /// Notes a new object of a class that nobody called.
    pub(crate) fn note_made(&mut self, new: Ref) {
        if let Some(made) = self.ends.as_ref().map(|ends| ends.made) {
            made(self, new);
        }
    }

    /// Lets all objects that are left do what they have to do, for a program that ends. `exits` says
    /// whether it did that by itself.
    pub(crate) fn end_all(&mut self, exits: bool) {
        if let Some(finish) = self.ends.as_ref().map(|ends| ends.finish) {
            finish(self, exits);
        }
    }

    /// Writes all output, for a program that ends.
    pub(crate) fn finish(&mut self) {
        // An incomplete text isn't part of the output.
        self.drop_capture();
        self.flush();
        if let Some(texts) = self.known_texts() {
            texts.kept = None;
            if let Some(Outer { kept: None, waiting, settled }) = texts.outer.first() {
                write_output(waiting, *settled);
            }
        }
        if let Some(finish) = self.files.as_ref().map(|files| files.finish) {
            finish(self);
        }
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn flush(&mut self) {
        if self.capture > 0 {
            // A captured text isn't output, but there is no room for all of it in the buffer.
            let from = self.capture - 1;
            self.texts.get_or_insert_default().captured.extend(&self.buffer[from..self.size]);
            self.size = from;
            return;
        }
        if let Some(kept) = self.texts.as_mut().and_then(|texts| texts.kept.as_mut()) {
            kept.extend(&self.buffer[..self.size]);
            (self.size, self.settled) = (0, 0);
            return;
        }
        if !write_output(&self.buffer[..self.size], self.settled) {
            // The reader has closed the pipe, for example after `| head`.
            os::leave(1);
        }
        (self.size, self.settled) = (0, 0);
    }
}

/// Says what a traceback ends with from here on.
pub(crate) fn set_last_line(cx: &mut Context, line: Text) {
    cx.last_line = Some(line);
}

/// Writes output that starts with raw bytes, up to `settled`. Returns whether that worked.
fn write_output(output: &[u8], settled: usize) -> bool {
    if cfg!(unix) {
        // Text is written like bytes here, so both go out at once.
        return os::write_all(1, output);
    }
    let (raw, text) = output.split_at(if settled == UNKNOWN { 0 } else { settled });
    os::write_all(1, raw) && os::write_text(1, text)
}

/// Starts to keep the output of a docstring's example instead of writing it.
pub(crate) fn example_starts(cx: &mut Context) {
    cx.flush();
    cx.texts().kept = Some(vec![]);
}

/// Ends that, and returns what was printed in the meantime.
pub fn example_ends(cx: &mut Context) -> Ref {
    cx.flush();
    let kept = cx.texts().kept.take().unwrap_or_default();
    text::new(cx, &[&String::from_utf8_lossy(&kept)])
}

/// Starts to keep the output, so that the program can send it elsewhere.
pub(crate) fn output_starts(cx: &mut Context) {
    let waiting = cx.buffer[..cx.size].to_vec();
    let settled = cx.settled;
    (cx.size, cx.settled) = (0, 0);
    let texts = cx.texts();
    let kept = texts.kept.replace(vec![]);
    texts.outer.push(Outer { kept, waiting, settled });
}

/// Returns what was printed since the last time.
pub fn output_taken(cx: &mut Context) -> Ref {
    cx.flush();
    let kept = cx.texts().kept.replace(vec![]).unwrap_or_default();
    text::new(cx, &[&String::from_utf8_lossy(&kept)])
}

/// Ends that. What waited goes on where it was.
pub(crate) fn output_ends(cx: &mut Context) {
    cx.flush();
    let texts = cx.texts();
    let Some(Outer { kept, waiting, settled }) = texts.outer.pop() else { return };
    texts.kept = kept;
    cx.buffer[..waiting.len()].copy_from_slice(&waiting);
    (cx.size, cx.settled) = (waiting.len(), settled);
}
