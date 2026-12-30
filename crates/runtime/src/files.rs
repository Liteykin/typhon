//! Files with text or bytes, and the program's input and output.
//!
//! Each open file has a number, and belongs to an object of the program. When that object is freed,
//! its file is closed. What was read stays in a buffer until the program takes it. For text, the
//! buffer has complete characters, with `\n` at the end of each line.

use crate::clib::find_byte;
use crate::lists::List;
use crate::objects::Ref;
use crate::os;
use crate::room::Room;
use crate::text::{self, Text};
use crate::texts::quoted;
use crate::{Context, bytes, context, exports, hooks};
use alloc::{boxed::Box, ffi::CString, format, string::String, vec, vec::Vec};
use core::cell::Cell;
use core::ffi::{CStr, c_int};
use core::mem::MaybeUninit;
use core::ops::Range;
use core::str::Utf8Error;
use typhon_abi::{Failure, reading};

/// How much to read or write at once.
const CHUNK: usize = 1 << 16;
/// The size of CPython's chunks. It makes a difference if some of the text isn't UTF-8, or if a
/// program writes right after reading.
const CHUNK_OF_PYTHON: usize = 1 << 13;

const INPUT: i64 = 0;
const OUTPUT: i64 = 1;
const ERRORS: i64 = 2;
/// While output goes elsewhere, the objects for the outputs around that have numbers from here on.
const OUTER: i64 = 1 << 40;
const OUTER_ERRORS: i64 = 1 << 41;
/// An object for such an output that is over.
const LEFT: i64 = -2;

pub struct Files {
    all: Vec<File>,
    /// The arguments of the program, once it asked for them.
    arguments: Vec<String>,
    /// These end a program with files. Calling them through pointers keeps them out of all other
    /// programs.
    pub finish: fn(&mut Context),
    pub gone: fn(&mut Context, Ref),
    /// What went to the errors since the program sends them elsewhere, from the outside in.
    errors: Vec<Vec<u8>>,
}

/// The last bytes that weren't UTF-8, where the mistake is, and what is wrong with it.
#[derive(Default)]
struct Undecoded {
    data: Vec<u8>,
    place: Range<usize>,
    why: &'static str,
}

struct File {
    /// The system's number for it, or -1 if it isn't open.
    handle: c_int,
    /// The object that it belongs to.
    owner: Ref,
    reads: bool,
    writes: bool,
    lines: Lines,
    mistakes: Mistakes,
    /// Whether every line is written right away.
    by_line: bool,
    /// Whether to skip a byte order mark at the start, or write one.
    has_mark: bool,
    /// Whether a loop is going over it.
    in_loop: bool,
    /// Whether it has bytes instead of text. Then all of `input` is ready, and only `seen` counts.
    is_binary: bool,
    /// What was read. Up to `ready` it is text, and the program has `seen` the first part of it.
    /// From `raw` to `taken` there are bytes that aren't a complete character or line yet, and
    /// after them those of the next chunks.
    input: Vec<u8>,
    seen: usize,
    ready: usize,
    raw: usize,
    taken: usize,
    last: Chunk,
    /// The number of bytes for each character in the chunk before `seek`.
    each: f64,
    /// Whether the bytes from `raw` start with a `\r` that was read, but may be the first half of a
    /// line end.
    keeps: bool,
    /// Whether the text may have other places than its bytes.
    is_changed: bool,
    undecoded: Undecoded,
    /// Whether the start of the file wasn't read yet, where a byte order mark can be.
    is_new: bool,
    /// Whether the system supports `seek` for it. Then a read also always returns as much as there
    /// is.
    has_places: bool,
    /// Whether the descriptor stays open when this is closed.
    is_lent: bool,
    output: Vec<u8>,
    /// The path to delete in the end, and whether `close` is the end. Otherwise it is there until
    /// the object is gone.
    passing: Option<Box<(CString, bool)>>,
}

/// The part of a file that was read last.
#[derive(Default)]
struct Chunk {
    /// How many bytes it has.
    size: usize,
    /// Where its text starts.
    start: usize,
    /// How many bytes of its first character were in the chunk before.
    left: usize,
    /// Whether the chunk before ends with a `\r`, which may be the first half of a line end.
    is_after_return: bool,
    /// Whether CPython still knows it, so that it can find a place in it.
    is_known: bool,
}

/// What ends a line, by the program's `newline` argument.
#[derive(Clone, Copy, PartialEq)]
enum Lines {
    /// Any line end, and the program sees `\n` for each of them.
    Any,
    /// Any line end, and the program sees it unchanged.
    Kept,
    Only(&'static str),
}

/// What to do with bytes that aren't UTF-8.
#[derive(Clone, Copy, PartialEq)]
enum Mistakes {
    Stop,
    Replace,
    Ignore,
}

/// A failure, with a message if it isn't always the same.
pub struct Problem(Failure, Option<String>);

type Result<T> = core::result::Result<T, Problem>;

impl From<Failure> for Problem {
    fn from(failure: Failure) -> Problem {
        Problem(failure, None)
    }
}

impl Problem {
    /// The system's last error.
    #[cold]
    pub fn of_system(path: Option<&str>) -> Problem {
        let number = os::last_error();
        let failure = match os::meaning(number) {
            os::NOT_FOUND => Failure::FileMissing,
            os::EXISTS => Failure::FileIsThere,
            os::FORBIDDEN | os::NOT_ALLOWED => Failure::FileForbidden,
            os::IS_FOLDER => Failure::FileIsFolder,
            os::NO_FOLDER => Failure::FileNoFolder,
            os::BROKEN_PIPE => Failure::PipeBroken,
            _ => Failure::FileFailed,
        };
        let about = path.map_or(String::new(), |path| format!(": {path}"));
        Problem(failure, Some(os::describe(number) + &about))
    }

    pub fn value(message: impl Into<String>) -> Problem {
        Problem(Failure::WrongMode, Some(message.into()))
    }

    /// Whether a signal came before the file had something to read.
    fn is_signal(&self) -> bool {
        matches!(self, Problem(Failure::FileFailed, None))
    }
}

impl File {
    fn new(handle: c_int, owner: Ref, [reads, writes]: [bool; 2]) -> File {
        os::use_bytes(handle);
        File {
            handle,
            owner,
            reads,
            writes,
            lines: Lines::Any,
            mistakes: Mistakes::Stop,
            by_line: false,
            has_mark: false,
            in_loop: false,
            is_binary: false,
            input: vec![],
            seen: 0,
            ready: 0,
            raw: 0,
            taken: 0,
            last: Chunk::default(),
            each: 0.0,
            keeps: false,
            is_changed: false,
            undecoded: Undecoded::default(),
            is_new: true,
            has_places: os::lseek(handle, 0, os::FROM_HERE) >= 0,
            is_lent: false,
            output: vec![],
            passing: None,
        }
    }

    /// The file with a number of the system.
    fn of_number(number: i64, owner: Ref, use_: [bool; 2]) -> Result<File> {
        let handle = match c_int::try_from(number) {
            Ok(handle) if handle >= 0 => handle,
            _ if number < 0 => return Err(Problem::value("negative file descriptor")),
            _ => return Err(Problem::value("Python int too large to convert to C int")),
        };
        let is_missing = os::lseek(handle, 0, os::FROM_HERE) < 0 && os::last_error() == os::BAD_FILE;
        if is_missing {
            os::fail_with(os::NO_FILE);
        }
        if is_missing || os::read_to(handle, &mut Room::new(&mut [])) < 0 && os::last_error() == os::IS_FOLDER {
            return Err(Problem::of_system((!is_missing).then(|| format!("{number}")).as_deref()));
        }
        Ok(File::new(handle, owner, use_))
    }

    /// Reads once, with room for this many more bytes. Returns how many were read. If the program
    /// has to look at a signal first, the reading starts again after that.
    fn read_more(&mut self, room: usize) -> Result<usize> {
        self.flush()?;
        let count = os::read_more(self.handle, &mut self.input, room, os::read_unless_signal);
        usize::try_from(count).map_err(|_| match os::was_interrupted() {
            true => Failure::FileFailed.into(),
            false => Problem::of_system(None),
        })
    }

    /// Takes a chunk of the size that CPython would read, and turns it into text. Returns `false`
    /// at the end of the file.
    fn next_chunk(&mut self, size: usize) -> Result<bool> {
        if self.input.len() - self.taken < size && (self.has_places || self.taken == self.input.len()) {
            // Only what the program has seen makes room.
            self.input.drain(self.ready..self.raw);
            self.input.drain(..self.seen);
            self.taken -= self.raw - self.ready + self.seen;
            self.ready -= self.seen;
            (self.seen, self.raw) = (0, self.ready);
            while self.input.len() - self.taken < size {
                let is_all = self.read_more(size.max(CHUNK))? == 0;
                if is_all || !self.has_places {
                    break;
                }
            }
        }
        let from = self.taken;
        self.taken = self.input.len().min(from + size);
        self.decode(from, self.taken == from)?;
        Ok(self.taken > from || self.ready > self.last.start)
    }

    /// Gets this many bytes ready, or all that are left. Returns how many there are.
    fn bytes(&mut self, count: usize) -> Result<usize> {
        while self.input.len() - self.seen < count {
            // Only what the program has seen makes room.
            self.input.drain(..self.seen);
            self.seen = 0;
            if self.read_more((count - self.input.len()).clamp(CHUNK_OF_PYTHON, CHUNK))? == 0 {
                break;
            }
        }
        Ok(count.min(self.input.len() - self.seen))
    }

    /// Gets all bytes up to the end of the line ready, but at most `limit`.
    fn bytes_of_line(&mut self, limit: usize) -> Result<usize> {
        let mut looked = 0;
        loop {
            let is_end = self.bytes(looked + 1)? == looked;
            let ready = &self.input[self.seen..];
            if let Some(end) = find_byte(&ready[looked..], b'\n') {
                return Ok(limit.min(looked + end + 1));
            }
            looked = ready.len();
            if is_end || looked >= limit {
                return Ok(limit.min(looked));
            }
        }
    }

    /// Turns the bytes from `raw` into text, except for incomplete characters and lines. The last
    /// chunk starts at `from`.
    fn decode(&mut self, from: usize, is_end: bool) -> Result<()> {
        self.is_changed &= self.seen < self.ready;
        self.last = Chunk {
            size: self.taken - from,
            start: self.ready,
            left: from - self.raw - self.keeps as usize,
            is_after_return: self.keeps,
            is_known: true,
        };
        if self.is_new && self.has_mark {
            const MARK: &[u8] = "\u{FEFF}".as_bytes();
            let new = &self.input[self.raw..self.taken];
            if new.starts_with(MARK) {
                self.raw += MARK.len();
                self.last.size = self.taken - self.raw;
            } else if MARK.starts_with(new) {
                // CPython accepts a mark that is cut off by the end of the file.
                self.raw = if is_end { self.taken } else { self.raw };
                return Ok(());
            }
        }
        self.is_new = false;
        let new = &self.input[self.raw..self.taken];
        let mut size = match str::from_utf8(new) {
            Ok(_) => new.len(),
            Err(problem) if !is_end && is_start(&new[problem.valid_up_to()..]) => problem.valid_up_to(),
            Err(problem) if self.mistakes == Mistakes::Stop => return Err(self.mistake(from, problem)),
            Err(_) => self.leave_out_mistakes(is_end),
        };
        let new = &self.input[self.raw..self.raw + size];
        let has_ends = matches!(self.lines, Lines::Any | Lines::Kept) && find_byte(new, b'\r').is_some();
        // A `\n` can come after it.
        self.keeps = has_ends && !is_end && new.ends_with(b"\r");
        self.is_changed |= has_ends;
        size -= self.keeps as usize;
        if has_ends && self.lines == Lines::Any {
            self.translate(size);
        } else {
            if self.raw > self.ready {
                self.input.copy_within(self.raw..self.raw + size, self.ready);
            }
            self.ready += size;
        }
        self.raw += size;
        Ok(())
    }

    /// Turns the next bytes into text with `\n` at the end of every line.
    fn translate(&mut self, size: usize) {
        let end = self.raw + size;
        let mut from = self.raw;
        while from < end {
            let rest = &self.input[from..end];
            let line = find_byte(rest, b'\r').unwrap_or(rest.len());
            self.input.copy_within(from..from + line, self.ready);
            self.ready += line;
            from += line;
            if from < end {
                self.input[self.ready] = b'\n';
                self.ready += 1;
                from += 1 + self.input[from + 1..end].starts_with(b"\n") as usize;
            }
        }
    }

    /// Replaces or skips all new bytes that aren't UTF-8. Returns the size of the text.
    #[cold]
    fn leave_out_mistakes(&mut self, is_end: bool) -> usize {
        let new = &self.input[self.raw..self.taken];
        let mut text = Vec::with_capacity(new.len());
        let mut left = 0;
        let mut chunks = new.utf8_chunks().peekable();
        while let Some(chunk) = chunks.next() {
            text.extend(chunk.valid().as_bytes());
            let wrong = chunk.invalid();
            if chunks.peek().is_none() && !is_end && is_start(wrong) {
                left = wrong.len();
            } else if !wrong.is_empty() && self.mistakes == Mistakes::Replace {
                text.extend("\u{FFFD}".as_bytes());
            }
        }
        let size = text.len();
        let raw = self.taken - left;
        self.input.splice(self.raw..raw, text);
        self.taken = self.raw + size + left;
        self.is_changed = true;
        size
    }

    /// Describes the error in the new bytes. If the program continues, it gets the next chunk.
    #[cold]
    fn mistake(&mut self, from: usize, problem: Utf8Error) -> Problem {
        let new = &self.input[self.raw..self.taken];
        let at = problem.valid_up_to();
        let size = problem.error_len().unwrap_or(new.len() - at);
        let byte = new[at];
        // The `\r` at the start is from the chunk before.
        let at = at - self.keeps as usize;
        let what = match size {
            1 => format!("byte {byte:#04x} in position {at}"),
            _ => format!("bytes in position {at}-{}", at + size - 1),
        };
        let why = match problem.error_len() {
            None => "unexpected end of data",
            _ if matches!(byte, 0x80..=0xC1 | 0xF5..) => "invalid start byte",
            _ => "invalid continuation byte",
        };
        self.undecoded = Undecoded { data: new[self.keeps as usize..].to_vec(), place: at..at + size, why };
        // The bytes that were left from the chunk before stay.
        let left = from - self.raw;
        self.input.copy_within(self.raw..from, self.taken - left);
        self.raw = self.taken - left;
        Problem(Failure::NotUtf8, Some(format!("'utf-8' codec can't decode {what}: {why}")))
    }

    /// A part of the text that is ready.
    fn text(&self, place: Range<usize>) -> &str {
        assert!(place.end <= self.ready, "this isn't text yet");
        // SAFETY: `decode` only puts text there, and all positions are between characters.
        unsafe { str::from_utf8_unchecked(&self.input[place]) }
    }

    fn unseen(&self) -> &str {
        self.text(self.seen..self.ready)
    }

    /// The size of the first line, if all of it is there. The first `looked` bytes have no line
    /// end.
    fn end_of_line(&self, looked: usize) -> Option<usize> {
        let text = self.unseen();
        let end = match self.lines {
            Lines::Any => looked + find_byte(&text.as_bytes()[looked..], b'\n')? + 1,
            Lines::Kept => {
                let at = looked + text.as_bytes()[looked..].iter().position(|b| matches!(b, b'\r' | b'\n'))?;
                at + 1 + text[at..].starts_with("\r\n") as usize
            }
            Lines::Only(end) => {
                // The first half of the line end can be among the bytes before.
                let from = looked.saturating_sub(1);
                let from = if text.is_char_boundary(from) { from } else { looked };
                from + text::find(&text[from..], end)? + end.len()
            }
        };
        Some(end)
    }

    /// Goes to the next line, or by at most `limit` characters. Returns the range in `input`.
    fn line(&mut self, limit: Option<usize>) -> Result<Range<usize>> {
        let mut looked = 0;
        let size = loop {
            if let Some(size) = self.end_of_line(looked) {
                break size;
            }
            looked = self.unseen().len();
            // CPython reads something even for a limit of 0 characters.
            let is_enough = |limit| looked > 0 && looked >= limit && text::characters(self.unseen()) >= limit;
            if limit.is_some_and(is_enough) || !self.next_chunk(CHUNK_OF_PYTHON)? {
                break self.unseen().len();
            }
        };
        let size = limit.map_or(size, |limit| size_of(&self.unseen()[..size], limit));
        self.seen += size;
        Ok(self.seen - size..self.seen)
    }

    /// Goes on by this many characters. Returns their range in `input`.
    fn characters(&mut self, count: usize) -> Result<Range<usize>> {
        loop {
            let found = text::characters(self.unseen());
            if found >= count {
                break;
            }
            // CPython estimates the number of bytes from the last chunk.
            let size = (self.bytes_of_character().max(1.0) * (count - found) as f64) as usize;
            if !self.next_chunk(size.max(CHUNK_OF_PYTHON))? {
                break;
            }
        }
        let size = size_of(self.unseen(), count);
        self.seen += size;
        Ok(self.seen - size..self.seen)
    }

    /// The number of bytes for each character in the last chunk.
    fn bytes_of_character(&self) -> f64 {
        let Chunk { size, start, .. } = self.last;
        match text::characters(self.text(start..self.ready)) {
            _ if size == 0 => self.each,
            0 => 0.0,
            count => size as f64 / count as f64,
        }
    }

    /// Goes to the end. Returns the range in `input` of everything up to there.
    fn rest(&mut self) -> Result<Range<usize>> {
        while self.read_more(CHUNK)? > 0 {}
        let from = core::mem::replace(&mut self.taken, self.input.len());
        self.decode(from, true)?;
        let start = core::mem::replace(&mut self.seen, self.ready);
        Ok(start..self.ready)
    }

    /// The number of bytes from here to the end, if the system knows it.
    fn left(&self) -> usize {
        let seek = |offset, whence| os::lseek(self.handle, offset, whence);
        let here = seek(0, os::FROM_HERE);
        if here < 0 {
            return 0;
        }
        let end = seek(0, os::FROM_END);
        seek(here, os::FROM_START);
        (end - here).max(0) as usize
    }

    fn write(&mut self, text: &str) -> Result<()> {
        if !self.input.is_empty() {
            // CPython goes on after the last chunk that it read, wherever that ends.
            if self.seen < self.ready || self.raw < self.input.len() {
                return Err(Failure::WriteAfterRead.into());
            }
            let in_loop = self.in_loop;
            self.go_to(0, os::FROM_HERE)?;
            self.in_loop = in_loop;
        }
        if self.has_mark && self.output.is_empty() && self.place() == 0 {
            self.output.extend("\u{FEFF}".as_bytes());
        }
        let end = match self.lines {
            Lines::Any => os::LINE_END,
            Lines::Kept => "\n",
            Lines::Only(end) => end,
        };
        match end {
            "\n" if text.len() >= CHUNK => {
                self.flush()?;
                return self.write_now(text.as_bytes());
            }
            "\n" => self.output.extend_from_slice(text.as_bytes()),
            _ => self.output.extend(text.replace('\n', end).as_bytes()),
        }
        if self.output.len() >= CHUNK || self.by_line && text.contains('\n') {
            self.flush()?;
        }
        Ok(())
    }

    fn write_now(&self, bytes: &[u8]) -> Result<()> {
        if os::write_all(self.handle, bytes) { Ok(()) } else { Err(Problem::of_system(None)) }
    }

    fn flush(&mut self) -> Result<()> {
        if self.output.is_empty() {
            return Ok(());
        }
        let result = self.write_now(&self.output);
        self.output.clear();
        result
    }

    /// The system's position in the file.
    fn place(&self) -> i64 {
        os::lseek(self.handle, 0, os::FROM_HERE)
    }

    fn tell(&mut self) -> Result<i64> {
        if self.is_binary {
            // Bytes that aren't written yet count from here, even if the system will append them at
            // the end.
            let place = self.place();
            let unseen = self.input.len() - self.seen;
            return if place < 0 {
                Err(Problem::of_system(None))
            } else {
                Ok(place - unseen as i64 + self.output.len() as i64)
            };
        }
        if self.in_loop {
            return Err(Problem(Failure::FileFailed, Some("telling position disabled by next() call".into())));
        }
        self.flush()?;
        let place = self.place();
        if place < 0 {
            let message = "underlying stream is not seekable";
            return Err(Problem(Failure::NotWritable, Some(message.into())));
        }
        if self.keeps || self.seen < self.ready && self.is_changed {
            return self.place_in_chunk(place).ok_or(Failure::PlaceUnknown.into());
        }
        Ok(place - (self.input.len() - self.raw + self.ready - self.seen) as i64)
    }

    /// The place in the file after what the program has seen, by reading the last chunk again.
    ///
    /// Between the two halves of a line end, CPython returns a number that has more than the place.
    /// It can also do that after the first half. So this looks for the place in the same way, and
    /// returns nothing then.
    fn place_in_chunk(&self, place: i64) -> Option<i64> {
        let Chunk { size, start, left, is_after_return, is_known } = self.last;
        let count = text::characters(self.text(start..self.seen.max(start)));
        if !is_known || self.has_mark || self.seen < start {
            return None;
        }
        let from = place - (self.input.len() - self.taken + size + left) as i64;
        let bytes = self.bytes_again(from, size + left, place)?;
        let text = match str::from_utf8(&bytes) {
            Ok(text) => text,
            Err(problem) if is_start(&bytes[problem.valid_up_to()..]) => {
                str::from_utf8(&bytes[..problem.valid_up_to()]).unwrap_or_default()
            }
            Err(_) => return None,
        };
        let mut reader = Reader { count: 0, has_return: is_after_return, joins: self.lines == Lines::Any };
        // It starts about where the place has to be, and goes back until it isn't too far.
        let guess = (self.bytes_of_character() * count as f64) as usize;
        let (mut at, mut back) = (guess.min(size), 1);
        while at > 0 {
            let whole = text.floor_char_boundary(at);
            let mut near = Reader { ..reader };
            near.read(&text[..whole]);
            if near.count > count {
                (at, back) = (at.saturating_sub(back), back * 2);
            } else if whole < at {
                (at, back) = (whole, 1);
            } else {
                (at, reader) = (whole, near);
                break;
            }
        }
        let mut rest = text[at..].chars();
        while reader.count < count {
            reader.take(rest.next()?);
        }
        let is_clean = reader.count == count && !reader.has_return;
        is_clean.then(|| from + (text.len() - rest.as_str().len()) as i64)
    }

    /// Reads a part of the file again, and goes back to `place`.
    fn bytes_again(&self, from: i64, size: usize, place: i64) -> Option<Vec<u8>> {
        let mut bytes = Vec::with_capacity(size);
        os::lseek(self.handle, from, os::FROM_START);
        let mut left = size;
        while left > 0 && os::read_more(self.handle, &mut bytes, left, os::read_to) > 0 {
            left = size.saturating_sub(bytes.len());
        }
        os::lseek(self.handle, place, os::FROM_START);
        bytes.truncate(size);
        (bytes.len() == size).then_some(bytes)
    }

    fn go_to(&mut self, offset: i64, whence: c_int) -> Result<i64> {
        self.flush()?;
        let place = os::lseek(self.handle, offset, whence);
        if place < 0 {
            return Err(Problem::of_system(None));
        }
        self.each = self.bytes_of_character();
        self.input.clear();
        (self.seen, self.ready, self.raw, self.taken, self.last) = (0, 0, 0, 0, Chunk::default());
        (self.keeps, self.is_changed, self.in_loop, self.is_new) = (false, false, false, place == 0);
        Ok(place)
    }

    fn seek(&mut self, offset: i64, whence: i64) -> Result<i64> {
        if self.is_binary {
            let unseen = if whence == 1 { self.input.len() - self.seen } else { 0 };
            return match whence {
                0..=2 => {
                    self.go_to(offset - unseen as i64, [os::FROM_START, os::FROM_HERE, os::FROM_END][whence as usize])
                }
                _ => Err(Problem::value(format!("whence value {whence} unsupported"))),
            };
        }
        let not_supported = |message: &str| Err(Problem(Failure::NotWritable, Some(message.into())));
        match (whence, offset) {
            (1, 0) => {
                let place = self.tell()?;
                self.go_to(place, os::FROM_START)
            }
            (1, _) => not_supported("can't do nonzero cur-relative seeks"),
            (2, 0) => self.go_to(0, os::FROM_END),
            (2, _) => not_supported("can't do nonzero end-relative seeks"),
            (0, ..0) => Err(Problem::value(format!("negative seek position {offset}"))),
            (0, _) => self.go_to(offset, os::FROM_START),
            _ => Err(Problem::value(format!("invalid whence ({whence}, should be 0, 1 or 2)"))),
        }
    }

    fn set_lines(&mut self, end: Option<&str>) -> Result<()> {
        self.lines = match end {
            None => Lines::Any,
            Some("") => Lines::Kept,
            Some("\n") => Lines::Only("\n"),
            Some("\r") => Lines::Only("\r"),
            Some("\r\n") => Lines::Only("\r\n"),
            Some(other) => return Err(Problem::value(format!("illegal newline value: {other}"))),
        };
        Ok(())
    }

    fn set_encoding(&mut self, name: &str) -> Result<()> {
        self.has_mark = reading::encoding(name).ok_or(Failure::OtherEncoding)?;
        Ok(())
    }

    fn set_mistakes(&mut self, errors: &str) -> Result<()> {
        self.mistakes = match errors {
            "strict" => Mistakes::Stop,
            "replace" => Mistakes::Replace,
            "ignore" => Mistakes::Ignore,
            // Every text has its bytes, so none of these has anything to do.
            "backslashreplace" | "namereplace" | "surrogateescape" | "surrogatepass" | "xmlcharrefreplace"
                if !self.reads =>
            {
                Mistakes::Stop
            }
            _ => return Err(Failure::OtherEncoding.into()),
        };
        Ok(())
    }

    /// Cuts the file off, or makes it longer, and returns its new size.
    fn cut(&mut self, size: Option<i64>) -> Result<i64> {
        self.flush()?;
        // What the program hasn't seen can be different after this, so it is read again.
        let known = if self.is_binary { self.seen } else { self.taken };
        let place = os::lseek(self.handle, -((self.input.len() - known) as i64), os::FROM_HERE);
        self.input.truncate(known);
        let size = size.unwrap_or(place);
        if os::again(|| os::cut(self.handle, size) as isize) < 0 {
            return Err(Problem::of_system(None));
        }
        Ok(size)
    }

    fn close(&mut self) -> Result<()> {
        let result = self.flush();
        if !self.is_lent {
            os::close(self.handle);
        }
        let (owner, passing) = (self.owner, self.passing.take());
        *self = File::new(-1, Ref::NONE, [false, false]);
        match passing {
            Some(passing) if !passing.1 => (self.owner, self.passing) = (owner, Some(passing)),
            Some(passing) => return result.and(delete(&passing.0)),
            None => {}
        }
        result
    }

    /// Closes the file for good.
    fn end(&mut self) -> Result<()> {
        let result = if self.handle < 0 { Ok(()) } else { self.close() };
        let deleted = self.passing.take().map_or(Ok(()), |passing| delete(&passing.0));
        self.owner = Ref::NONE;
        result.and(deleted)
    }
}

/// Deletes a file, unless somebody else did.
fn delete(path: &CStr) -> Result<()> {
    if os::unlink(path.into()) < 0 && os::meaning(os::last_error()) != os::NOT_FOUND {
        return Err(Problem::of_system(Some(&format!("'{}'", path.to_string_lossy()))));
    }
    Ok(())
}

/// Whether further bytes can turn these into a character. CPython also waits for the last byte of a
/// surrogate, although that never is a character.
fn is_start(bytes: &[u8]) -> bool {
    let is_open = str::from_utf8(bytes).is_err_and(|problem| problem.error_len().is_none());
    is_open || matches!(bytes, [0xED, 0xA0..=0xBF])
}

/// Counts the characters that a program sees of a text.
struct Reader {
    count: usize,
    /// Whether the last one is a `\r` that isn't counted yet, because a `\n` may follow.
    has_return: bool,
    /// Whether both halves of a line end are one character.
    joins: bool,
}

impl Reader {
    fn take(&mut self, character: char) {
        let ends_line = character == '\n' && self.has_return && self.joins;
        self.count += (self.has_return && !ends_line) as usize + (character != '\r') as usize;
        self.has_return = character == '\r';
    }

    fn read(&mut self, text: &str) {
        text.chars().for_each(|character| self.take(character));
    }
}

/// The number of bytes that this many characters take, or the size of the whole text.
fn size_of(text: &str, characters: usize) -> usize {
    match text.as_bytes().get(..characters) {
        None => text.len(),
        Some(start) if start.is_ascii() => characters,
        Some(_) => text.char_indices().nth(characters).map_or(text.len(), |(at, _)| at),
    }
}

/// An object of the library that starts with the number of its file, which is below 0 once the file
/// is closed. `None` is the output. Compiled code only passes such objects for it.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Stream(Ref);

impl Stream {
    fn place<'s>(self) -> Option<&'s Cell<i64>> {
        // SAFETY: the object starts with an int, and there is a single thread.
        (!self.0.is_none()).then(|| unsafe { &*self.0.fields().cast() })
    }

    fn number(self) -> i64 {
        self.place().map_or(OUTPUT, Cell::get)
    }
}

impl Context {
    fn files(&mut self) -> &mut Files {
        self.files.get_or_insert_with(|| {
            let standard = |(handle, use_)| File::new(handle, Ref::NONE, use_);
            let mut all: Vec<File> =
                [(0, [true, false]), (1, [false, true]), (2, [false, true])].into_iter().map(standard).collect();
            // Only where lines usually end with something else, the program gets `\n` for each end.
            all[INPUT as usize].lines = if os::LINE_END == "\n" { Lines::Only("\n") } else { Lines::Any };
            all[ERRORS as usize].by_line = true;
            Box::new(Files { all, arguments: vec![], finish, gone, errors: vec![] })
        })
    }

    /// The program's arguments, if they aren't those of the process.
    pub(crate) fn set_arguments(&mut self, arguments: Vec<String>) {
        self.files().arguments = arguments;
    }

    /// Runs `code` with an open file, and passes on its failure. It runs again after a signal, and
    /// finds in the file what was read before.
    fn with_file<T: Default>(&mut self, number: i64, mut code: impl FnMut(&mut File) -> Result<T>) -> T {
        let number = match number {
            OUTER_ERRORS.. => ERRORS,
            OUTER.. => OUTPUT,
            _ => number,
        };
        loop {
            let file = usize::try_from(number).ok().and_then(|number| self.files().all.get_mut(number));
            let result = match file {
                Some(file) if file.handle >= 0 => code(file),
                _ if number == LEFT => Err(Problem(
                    Failure::NotYet,
                    Some("using a redirected output after its `with` is not supported yet".into()),
                )),
                _ => Err(Failure::FileClosed.into()),
            };
            match result {
                Ok(value) => return value,
                Err(problem) if problem.is_signal() && hooks::tell_signal(self) => {
                    if self.failure().is_some() {
                        return T::default();
                    }
                }
                Err(problem) => {
                    if problem.0 == Failure::NotUtf8 {
                        self.keep_undecoded(number as usize);
                    }
                    return self.fail_as(problem);
                }
            }
        }
    }

    /// Notes the `args` of the exception for bytes that aren't UTF-8.
    #[cold]
    fn keep_undecoded(&mut self, number: usize) {
        let Undecoded { data, place, why } = core::mem::take(&mut self.files().all[number].undecoded);
        let data = bytes::shown(self, &data);
        self.arguments = Some(format!("'utf-8', {data}, {}, {}, '{why}'", place.start, place.end).into());
    }

    #[cold]
    pub fn fail_as<T: Default>(&mut self, Problem(failure, message): Problem) -> T {
        match message {
            Some(message) => self.fail_with(failure, message),
            None => self.fail::<()>(failure),
        }
        T::default()
    }

    /// Reads from a file, and returns a text.
    fn text_from(&mut self, number: i64, mut find: impl FnMut(&mut File) -> Result<Range<usize>>) -> Ref {
        if number == INPUT {
            // The output may contain a question that the input answers.
            self.flush_early();
        }
        let place = self.with_file(number, |file| {
            if !file.reads {
                return Err(Failure::NotReadable.into());
            }
            if file.is_binary {
                return Err(both_kinds());
            }
            find(file)
        });
        if self.failure().is_some() || place.is_empty() {
            return text::empty();
        }
        text::from_context(self, |cx| cx.files().all[number as usize].text(place.clone()))
    }
}

/// Writes what is left in all files, before the program ends.
fn finish(cx: &mut Context) {
    for file in &mut cx.files().all {
        // A failure can't be reported any more.
        let _ = if file.passing.is_some() { file.end() } else { file.flush() };
    }
}

/// Closes the file of an object that is freed.
fn gone(cx: &mut Context, owner: Ref) {
    if let Some(file) = cx.files().all.iter_mut().find(|file| file.owner == owner) {
        let _ = file.end();
    }
}

/// Opens a file. After a zero byte, `path` has the number of one that is open already.
pub fn open(cx: &mut Context, owner: Ref, path: Text, mode: Text) -> i64 {
    let path_shown = |cx: &mut Context| quoted(cx, path);
    let result = open_as(mode.str()).and_then(|(flags, use_)| {
        if let Some(Ok(number)) = path.str().strip_prefix('\0').map(str::parse) {
            return File::of_number(number, owner, use_);
        }
        let Ok(name) = CString::new(path.str()) else { return Err(Problem::value(os::HAS_ZERO)) };
        let handle = os::open_file(&name, flags, 0o666);
        // The system only reports that it is a folder when it is read.
        if handle >= 0 && use_[0] && os::read_to(handle, &mut Room::new(&mut [])) < 0 {
            let problem = Problem::of_system(Some(&path_shown(cx)));
            os::close(handle);
            return Err(problem);
        }
        if handle < 0 {
            return Err(Problem::of_system(Some(&path_shown(cx))));
        }
        Ok(File::new(handle, owner, use_))
    });
    let mut file = match result {
        Ok(file) => file,
        Err(problem) => return cx.fail_as(problem),
    };
    if mode.str().contains('a') {
        os::lseek(file.handle, 0, os::FROM_END);
    }
    file.by_line = file.writes && os::is_terminal(file.handle);
    kept(cx, owner, file)
}

/// The same for something that is open already, such as a connection.
pub fn adopt(cx: &mut Context, owner: Ref, handle: i64) -> i64 {
    kept(cx, owner, File::new(handle as c_int, owner, [true, true]))
}

/// The number for a file from here on.
fn kept(cx: &mut Context, owner: Ref, file: File) -> i64 {
    owner.hold();
    let all = &mut cx.files().all;
    match all.iter().skip(ERRORS as usize + 1).position(|file| file.handle < 0 && file.passing.is_none()) {
        Some(free) => {
            all[free + ERRORS as usize + 1] = file;
            free as i64 + ERRORS + 1
        }
        None => {
            all.push(file);
            all.len() as i64 - 1
        }
    }
}

/// The flags for opening a file, and whether it can be read and written.
fn open_as(mode: &str) -> Result<(c_int, [bool; 2])> {
    let (kind, both) = match reading::mode(mode) {
        Ok(found) => found,
        Err(Some(problem)) => return Err(Problem::value(problem)),
        Err(None) => return Err(Failure::NoBytes.into()),
    };
    let [reads, writes] = [both || kind == 'r', both || kind != 'r'];
    let access = if both {
        os::READ_AND_WRITE
    } else if writes {
        os::WRITE_ONLY
    } else {
        0
    };
    let more = match kind {
        'r' => 0,
        'w' => os::CREATE | os::TRUNCATE,
        'a' => os::CREATE | os::APPEND,
        _ => os::CREATE | os::ONLY_NEW,
    };
    Ok((access | more | os::CLOSE_ON_EXEC, [reads, writes]))
}

/// Leaves the descriptor of a file open when the file is closed.
pub fn lend(cx: &mut Context, file: Stream) {
    cx.with_file(file.number(), |file| {
        file.is_lent = true;
        Ok(())
    })
}

/// Opens a file with all further options of Python's `open`.
#[expect(clippy::too_many_arguments)]
pub fn open_with(
    cx: &mut Context,
    owner: Ref,
    path: Text,
    mode: Text,
    buffering: i64,
    encoding: Text,
    errors: Text,
    lines: Text,
) -> i64 {
    let given = |text: Text| (!text.object().is_none()).then(|| text.str());
    let unfit = [(encoding, "an encoding"), (errors, "an errors"), (lines, "a newline")];
    if reading::mode(mode.str()) == Err(None)
        && let Some((_, what)) = unfit.into_iter().find(|&(text, _)| given(text).is_some())
    {
        return cx.fail_as(Problem::value(format!("binary mode doesn't take {what} argument")));
    }
    let number = exports::FileOpen(cx, owner, path, mode);
    if cx.failure().is_some() {
        return number;
    }
    let set = |file: &mut File| {
        match buffering {
            0 => return Err(Problem::value("can't have unbuffered text I/O")),
            1 => file.by_line = true,
            _ => {}
        }
        file.set_lines(given(lines))?;
        file.set_encoding(given(encoding).unwrap_or("utf-8"))?;
        file.set_mistakes(given(errors).unwrap_or("strict"))
    };
    // CPython has opened the file before it finds this mistake, too.
    cx.with_file(number, |file| set(file).inspect_err(|_| _ = file.close()));
    number
}

pub fn read(cx: &mut Context, file: Stream, count: i64) -> Ref {
    if let Ok(count) = usize::try_from(count) {
        return cx.text_from(file.number(), |file| file.characters(count));
    }
    // Most files are small. All of a large one is read directly into its final place.
    let known = usize::try_from(file.number()).ok().and_then(|number| cx.files().all.get_mut(number));
    if let Some(file) = known
        && file.reads
        && file.seen == file.ready
        && file.raw == file.input.len()
        && file.output.is_empty()
        && !file.has_mark
        && let size @ CHUNK.. = file.left()
    {
        let (handle, place, any) = (file.handle, file.place(), file.lines == Lines::Any);
        let is_fine = |bytes: &[u8]| !any || find_byte(bytes, b'\r').is_none();
        if let Some(whole) = text::fill(cx, size, |room| read_exactly(handle, room), is_fine) {
            return whole;
        }
        // The size of the file has changed, or its text can't be used as it is.
        os::lseek(handle, place, os::FROM_START);
    }
    cx.text_from(file.number(), File::rest)
}

/// Fills some memory from a file. Returns `false` unless that is exactly what the file has left.
fn read_exactly(handle: c_int, room: &mut Room) -> bool {
    read_all(handle, room) && os::read_to(handle, &mut Room::new(&mut [MaybeUninit::uninit()])) == 0
}

/// Fills some memory from a file. Returns `false` if the file ends before that.
fn read_all(handle: c_int, room: &mut Room) -> bool {
    while !room.is_full() && os::read_to(handle, room) > 0 {}
    room.is_full()
}

pub fn line(cx: &mut Context, file: Stream, limit: i64) -> Ref {
    line_of(cx, file.number(), limit)
}

fn line_of(cx: &mut Context, number: i64, limit: i64) -> Ref {
    if limit != FOR_LOOP {
        return cx.text_from(number, |file| file.line(usize::try_from(limit).ok()));
    }
    // Only the end of the file ends the loop.
    cx.with_file(number, |file| {
        file.in_loop = true;
        Ok(())
    });
    cx.text_from(number, |file| {
        let line = file.line(None)?;
        file.in_loop = !line.is_empty();
        Ok(line)
    })
}

/// The limit that stands for a line for `__next__`.
const FOR_LOOP: i64 = -2;

/// Implements `input`.
pub fn input(cx: &mut Context, prompt: Text) -> Ref {
    if !prompt.object().is_none() {
        cx.print_bytes(prompt.str().as_bytes());
    }
    let line = line_of(cx, INPUT, -1);
    if cx.failure().is_some() {
        return line;
    }
    let text = Text::of(line);
    if text.size() == 0 {
        cx.fail_as::<()>(Failure::EndOfInput.into());
        return line;
    }
    let Some(short) = text.str().strip_suffix('\n') else { return line };
    let short = text::part_of(cx, text, short);
    crate::objects::drop(cx, line);
    short
}

pub fn write(cx: &mut Context, file: Stream, text: Text) {
    let bytes = text.str().as_bytes();
    let number = file.number();
    match number {
        OUTPUT => return cx.print_bytes(bytes),
        OUTER_ERRORS.. | ERRORS => {
            // The outermost one is the real one.
            let errors = &mut cx.files().errors;
            let level = if number == ERRORS { errors.len() } else { (number - OUTER_ERRORS) as usize };
            if level > 0 {
                return errors[level - 1].extend(bytes);
            }
        }
        OUTER.. if bytes.is_empty() => return,
        OUTER.. => return cx.print_outer((number - OUTER) as usize, bytes),
        _ => {}
    }
    cx.with_file(
        file.number(),
        |file| if file.writes { file.write(text.str()) } else { Err(Failure::NotWritable.into()) },
    );
}

pub fn as_bytes(cx: &mut Context, file: Stream) {
    cx.with_file(file.number(), |file| {
        if !file.is_binary && !file.input.is_empty() {
            return Err(both_kinds());
        }
        (file.is_binary, file.by_line) = (true, false);
        Ok(())
    });
}

/// Fails for a program that reads both text and bytes. What CPython's text layer has read is
/// missing in its `buffer`.
#[cold]
fn both_kinds() -> Problem {
    Problem(Failure::NotYet, Some("reading both text and bytes from one file is not supported yet".into()))
}

/// Reads this many bytes, or all if `count` is below 0.
pub fn read_bytes(cx: &mut Context, file: Stream, count: i64) -> Ref {
    let count = usize::try_from(count).unwrap_or(usize::MAX);
    let known = cx.with_file(file.number(), |file| {
        file.flush()?;
        // A large part of a file is read directly into its final place.
        let size = if file.seen == file.input.len() { count.min(file.left()) } else { 0 };
        Ok((file.handle, file.place(), size))
    });
    if cx.failure().is_some() {
        return Ref::NONE;
    }
    if let (handle, place, size @ CHUNK..) = known {
        let is_whole = count == usize::MAX;
        let read = |room: &mut Room| if is_whole { read_exactly(handle, room) } else { read_all(handle, room) };
        if let Some(new) = bytes::fill(cx, size, read) {
            return new;
        }
        // The size of the file has changed.
        cx.with_file(file.number(), |file| file.go_to(place, os::FROM_START));
    }
    bytes_from(cx, file, |file| file.bytes(count))
}

pub fn line_of_bytes(cx: &mut Context, file: Stream, limit: i64) -> Ref {
    let limit = usize::try_from(limit).unwrap_or(usize::MAX);
    bytes_from(cx, file, |file| if limit == 0 { Ok(0) } else { file.bytes_of_line(limit) })
}

/// The bytes that are ready, or if there are none, those that one more read gives. They stay there.
pub fn peek(cx: &mut Context, file: Stream) -> Ref {
    let number = file.number();
    if number == INPUT {
        cx.flush_early();
    }
    let ready: Range<usize> = cx.with_file(number, |file| {
        if file.seen == file.input.len() {
            (file.seen, file.input) = (0, vec![]);
            file.read_more(CHUNK)?;
        }
        Ok(file.seen..file.input.len())
    });
    if cx.failure().is_some() {
        return Ref::NONE;
    }
    bytes::from_context(cx, ready.len(), |cx| &cx.files().all[number as usize].input[ready])
}

/// Makes a `bytes` from what `find` gets ready.
fn bytes_from(cx: &mut Context, file: Stream, mut find: impl FnMut(&mut File) -> Result<usize>) -> Ref {
    let number = file.number();
    if number == INPUT {
        cx.flush_early();
    }
    let found: Range<usize> = cx.with_file(number, |file| {
        let size = find(file)?;
        file.seen += size;
        Ok(file.seen - size..file.seen)
    });
    if cx.failure().is_some() {
        return Ref::NONE;
    }
    bytes::from_context(cx, found.len(), |cx| &cx.files().all[number as usize].input[found])
}

pub fn write_bytes(cx: &mut Context, file: Stream, data: List) {
    let data = data.bytes(cx);
    if matches!(file.number(), OUTPUT | ERRORS | OUTER..) && (cx.is_elsewhere() || !cx.files().errors.is_empty()) {
        return cx.fail_with(Failure::NotYet, "writing bytes to a redirected output is not supported yet".into());
    }
    if file.number() == OUTPUT {
        if !cx.print_raw(data) {
            let what = "writing bytes after so much text without `sys.stdout.flush()` is not supported yet";
            cx.fail_with(Failure::NotYet, what.into())
        }
        return;
    }
    cx.with_file(file.number(), |file| {
        if !file.input.is_empty() {
            // The program's position counts, not the system's.
            file.seek(0, 1)?;
        }
        if data.len() >= CHUNK {
            file.flush()?;
            return file.write_now(data);
        }
        file.output.extend_from_slice(data);
        if file.output.len() >= CHUNK { file.flush() } else { Ok(()) }
    });
}

pub fn flush(cx: &mut Context, file: Stream) {
    match file.number() {
        OUTPUT => return cx.flush(),
        number @ OUTER..OUTER_ERRORS => return cx.print_outer((number - OUTER) as usize, &[]),
        _ => {}
    }
    cx.with_file(file.number(), |file| {
        // In a loop, CPython then returns the position after the chunk, which is useless.
        if file.in_loop {
            (file.is_changed, file.last.is_known) = (true, false);
        }
        file.in_loop = false;
        file.flush()
    });
}

pub fn close(cx: &mut Context, file: Stream) {
    let number = file.number();
    if number < 0 {
        // Closing it again does nothing.
        return;
    }
    if number == OUTPUT {
        cx.flush();
    }
    if let Some(place) = file.place() {
        place.set(-1);
    }
    let owner = file.0;
    cx.with_file(number, |file| {
        let result = file.close();
        // The object still has to delete the file otherwise.
        if file.passing.is_none() {
            owner.let_go();
        }
        result
    });
}

pub fn seek(cx: &mut Context, file: Stream, offset: i64, whence: i64) -> i64 {
    cx.with_file(file.number(), |file| file.seek(offset, whence))
}

/// Changes how a file with text is read and written. What isn't given stays, which is `"?"` for
/// what ends a line.
pub fn change(cx: &mut Context, file: Stream, encoding: Text, errors: Text, lines: Text, by_line: i64) {
    let given = |text: Text| (!text.object().is_none()).then(|| text.str());
    let (is_output, lines) = (file.number() == OUTPUT, given(lines));
    flush(cx, file);
    if cx.failure().is_some() {
        return;
    }
    if is_output && by_line >= 0 {
        cx.interactive = by_line > 0;
    }
    cx.with_file(file.number(), |file| {
        if by_line >= 0 {
            file.by_line = by_line > 0;
        }
        if given(encoding).is_none() && given(errors).is_none() && lines == Some("?") {
            return Ok(());
        }
        if file.reads && (!file.input.is_empty() || file.last.size > 0) {
            let message = "It is not possible to set the encoding or newline of stream after the first read";
            return Err(Problem(Failure::NotReadable, Some(message.into())));
        }
        match lines {
            Some("?") => {}
            Some(end) if is_output && (end.contains('\r') || os::LINE_END != "\n") => {
                return Err(Failure::OtherEncoding.into());
            }
            end => file.set_lines(end)?,
        }
        if let Some(encoding) = given(encoding) {
            file.set_encoding(encoding)?;
        }
        // Those of another encoding don't stay.
        given(errors).or(given(encoding).map(|_| "strict")).map_or(Ok(()), |errors| file.set_mistakes(errors))
    });
}

/// Makes a file as long as `size` says, or as the program's position in it if that is -1.
pub fn cut(cx: &mut Context, file: Stream, size: i64) -> i64 {
    cx.with_file(file.number(), |file| if file.writes { file.cut((size != -1).then_some(size)) } else { Ok(-1) })
}

/// Deletes a file as soon as it is closed or, without `with_close`, once its object is gone.
pub fn delete_later(cx: &mut Context, file: Stream, path: Text, with_close: i64) {
    let path = CString::new(path.str()).expect("a file has this name");
    let mut passing = Some(Box::new((path, with_close != 0)));
    cx.with_file(file.number(), |file| {
        file.passing = passing.take();
        Ok(())
    });
}

/// Deletes the file of an object right now, if that is still to be done.
pub fn end(cx: &mut Context, owner: Ref) {
    let file = cx.files().all.iter_mut().find(|file| file.owner == owner && file.passing.is_some());
    if let Some(Err(problem)) = file.map(File::end) {
        cx.fail_as(problem)
    }
}

pub fn number_of(cx: &mut Context, file: Stream) -> i64 {
    with_open(cx, file, |file| file.handle.into())
}

pub fn is_terminal(cx: &mut Context, file: Stream) -> i64 {
    with_open(cx, file, |file| os::is_terminal(file.handle).into())
}

/// Runs `code` with a file. The message for a closed one has no full stop here, as in CPython.
fn with_open(cx: &mut Context, file: Stream, code: impl Fn(&mut File) -> i64) -> i64 {
    if file.number() < 0 {
        return cx.fail_as(Problem::value("I/O operation on closed file"));
    }
    cx.with_file(file.number(), |file| Ok(code(file)))
}

pub fn count_arguments(cx: &mut Context) -> i64 {
    let files = cx.files();
    if files.arguments.is_empty() {
        files.arguments = os::arguments().iter().map(|name| String::from_utf8_lossy(name).into_owned()).collect();
    }
    files.arguments.len() as i64
}

pub fn argument(cx: &mut Context, index: i64) -> Ref {
    let argument = cx.files().arguments[index as usize].clone();
    text::new(cx, &[&argument])
}

pub fn platform(cx: &mut Context) -> Ref {
    text::new(cx, &[os::NAME])
}

pub fn tell(cx: &mut Context, file: Stream) -> i64 {
    cx.with_file(file.number(), File::tell)
}

/// Starts to keep the output or the errors, so that the program can send them elsewhere.
pub fn aside_starts(cx: &mut Context, number: i64) {
    match number {
        OUTPUT => context::output_starts(cx),
        _ => cx.files().errors.push(vec![]),
    }
}

/// Returns what was written since the last time.
pub fn aside_taken(cx: &mut Context, number: i64) -> Ref {
    if number == OUTPUT {
        return context::output_taken(cx);
    }
    let errors = cx.files().errors.last_mut().map(core::mem::take).unwrap_or_default();
    text::new(cx, &[&String::from_utf8_lossy(&errors)])
}

pub fn aside_ends(cx: &mut Context, number: i64) {
    match number {
        OUTPUT => context::output_ends(cx),
        _ => drop(cx.files().errors.pop()),
    }
}
