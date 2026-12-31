//! Finds regular expressions in texts, and tries everything in the same order as Python.
//!
//! What is left to try is on a separate stack, so that no pattern and no text is too deep.

use crate::Context;
use crate::clib::find_byte;
use crate::lists::{self, List};
use crate::objects::{self, Ref};
use crate::text::{self, Text, characters};
use crate::unicode;
use crate::values::new_places;
use alloc::{boxed::Box, format, vec, vec::Vec};
use typhon_abi::pattern::{self, ALWAYS, Greed, Kind, One, Place, Problem, Step};
use typhon_abi::reading::is_space;
use typhon_abi::{Failure, Type};

/// The value for a group that didn't match, or for a loop that starts.
const NOWHERE: usize = usize::MAX;

/// What to go back to if something doesn't match.
pub enum Try {
    /// Continues with a step at a place.
    Step(u32, usize),
    /// Takes one letter less, but not below a place, and continues with a step.
    Less(u32, usize, usize),
    /// Takes one letter more, for a step that takes as few as possible and has this many.
    More(u32, usize, u32),
    /// Restores the old value of a register.
    Value(u32, usize),
}

#[derive(Default)]
pub struct Tries(Vec<Try>);

struct Search<'t> {
    code: &'t [i64],
    text: &'t str,
    /// Where each group starts and ends, the state of each loop, and the last group that ended.
    values: &'t mut [usize],
    groups: usize,
    tries: Box<Tries>,
    /// Where the match has to end, or must not end.
    has_to_reach: Option<usize>,
    cant_reach: Option<usize>,
}

struct NoMemory;

impl Search<'_> {
    fn width(&self, at: usize) -> Option<usize> {
        self.text.as_bytes().get(at).map(|&byte| match byte {
            0..0x80 => 1,
            0x80..0xE0 => 2,
            0xE0..0xF0 => 3,
            _ => 4,
        })
    }

    fn letter_before(&self, at: usize) -> Option<char> {
        match self.text.as_bytes()[..at].last() {
            Some(byte) if byte.is_ascii() => Some(*byte as char),
            _ => self.text[..at].chars().next_back(),
        }
    }

    /// The size of the letter at a place, if it matches.
    #[inline(always)]
    fn fits(&self, one: One, at: usize) -> Option<usize> {
        let byte = *self.text.as_bytes().get(at)?;
        match one {
            One::Byte(wanted) => (byte == wanted).then_some(1),
            One::InLine if byte == b'\n' => None,
            One::InLine | One::Any => self.width(at),
            One::Letter(wanted) => self.text[at..].starts_with(wanted).then(|| wanted.len_utf8()),
            One::Set(set) => {
                let letter = if byte.is_ascii() { byte as char } else { self.text[at..].chars().next()? };
                pattern::set_has(self.code, set, letter, is_kind).then(|| letter.len_utf8())
            }
        }
    }

    fn is_at(&self, place: Place, at: usize) -> bool {
        let bytes = self.text.as_bytes();
        match place {
            Place::Start => at == 0,
            Place::LineStart => at == 0 || bytes[at - 1] == b'\n',
            Place::End => at == bytes.len(),
            Place::LastEnd => at == bytes.len() || at + 1 == bytes.len() && bytes[at] == b'\n',
            Place::LineEnd => at == bytes.len() || bytes[at] == b'\n',
            Place::Word(is_edge, only_ascii) => {
                let in_word = |letter: Option<char>| {
                    letter.is_some_and(|letter| match letter.is_ascii() {
                        true => Kind::Word.has_ascii(letter as u8),
                        false => !only_ascii && is_kind(Kind::Word, letter),
                    })
                };
                (in_word(self.letter_before(at)) != in_word(self.text[at..].chars().next())) == is_edge
            }
        }
    }

    fn later(&mut self, new: Try) -> Result<(), NoMemory> {
        if self.tries.0.len() == self.tries.0.capacity() {
            self.tries.0.try_reserve(self.tries.0.len().max(16)).map_err(|_| NoMemory)?;
        }
        self.tries.0.push(new);
        Ok(())
    }

    /// Changes a register. Going back restores its old value.
    fn set(&mut self, register: u32, value: usize) -> Result<(), NoMemory> {
        let old = core::mem::replace(&mut self.values[register as usize], value);
        if self.tries.0.is_empty() || old == value { Ok(()) } else { self.later(Try::Value(register, old)) }
    }

    fn go_back(&mut self) -> Option<(u32, usize)> {
        loop {
            match self.tries.0.pop()? {
                Try::Step(step, at) => return Some((step, at)),
                Try::Value(register, old) => self.values[register as usize] = old,
                Try::Less(step, low, at) => {
                    let bytes = self.text.as_bytes();
                    let mut at = at - 1;
                    // If the next letter has to be this one, all other places are skipped.
                    if let Step::One(One::Byte(wanted)) = Step::read(self.code, step) {
                        while at > low && bytes[at] != wanted {
                            at -= 1;
                        }
                    }
                    while !self.text.is_char_boundary(at) {
                        at -= 1;
                    }
                    if at > low {
                        self.tries.0.push(Try::Less(step, low, at));
                    }
                    return Some((step, at));
                }
                Try::More(step, at, count) => {
                    let Step::Many(one, _, most, _) = Step::read(self.code, step) else { unreachable!() };
                    if let Some(width) = self.fits(one, at) {
                        let (at, count) = (at + width, count.saturating_add(1));
                        if count < most || most == ALWAYS {
                            self.tries.0.push(Try::More(step, at, count));
                        }
                        return Some((step + 1, at));
                    }
                }
            }
        }
    }

    /// The end of the match that starts here.
    fn from(&mut self, start: usize) -> Result<Option<usize>, NoMemory> {
        let registers = 2 * self.groups + 1;
        self.values[..registers].fill(NOWHERE);
        self.tries.0.clear();
        let (mut step, mut at) = (0, start);
        loop {
            let goes_on = match Step::read(self.code, step) {
                Step::One(one) => match self.fits(one, at) {
                    Some(width) => {
                        at += width;
                        true
                    }
                    None => false,
                },
                Step::At(place) => self.is_at(place, at),
                Step::Mark(mark) => {
                    self.set(mark - 2, at)?;
                    if mark % 2 == 1 {
                        self.set(2 * self.groups as u32, mark as usize / 2)?;
                    }
                    true
                }
                Step::Or(other) => {
                    // Most choices already fail at their first letter.
                    if let Step::One(one) = Step::read(self.code, step + 1)
                        && self.fits(one, at).is_none()
                    {
                        step = other;
                        continue;
                    }
                    self.later(Try::Step(other, at))?;
                    true
                }
                Step::Go(to) => {
                    step = to;
                    continue;
                }
                Step::Many(one, least, most, greed) => match self.many(one, least, most, greed, at) {
                    Some((low, end)) => {
                        at = end;
                        match greed {
                            Greed::Most if end > low => self.later(Try::Less(step + 1, low, end))?,
                            Greed::Least if least < most => self.later(Try::More(step, at, least))?,
                            _ => {}
                        }
                        true
                    }
                    None => false,
                },
                Step::Count(register) => {
                    let register = registers as u32 + register;
                    self.set(register, 0)?;
                    self.set(register + 1, NOWHERE)?;
                    true
                }
                Step::Again { register, least, most, is_greedy, body } => {
                    let register = registers + register as usize;
                    let count = self.values[register];
                    if count < least as usize {
                        self.set(register as u32, count + 1)?;
                        step = body;
                        continue;
                    }
                    if !is_greedy {
                        self.later(Try::Step(step + 2, at))?;
                    } else if self.has_more(register, most, at) {
                        self.later(Try::Step(step + 1, at))?;
                        self.set(register as u32, count + 1)?;
                        self.set(register as u32 + 1, at)?;
                        step = body;
                        continue;
                    }
                    true
                }
                Step::More { register, most, body } => {
                    let register = registers + register as usize;
                    if self.has_more(register, most, at) {
                        self.set(register as u32, self.values[register] + 1)?;
                        self.set(register as u32 + 1, at)?;
                        step = body;
                        continue;
                    }
                    false
                }
                Step::Hold(register) => {
                    let register = registers + register as usize;
                    (self.values[register], self.values[register + 1]) = (self.tries.0.len(), at);
                    true
                }
                Step::Settle(register, goes_back) => {
                    let register = registers + register as usize;
                    let from = self.values[register];
                    let mut kept = from;
                    for index in from..self.tries.0.len() {
                        if matches!(self.tries.0[index], Try::Value(..)) {
                            self.tries.0.swap(kept, index);
                            kept += 1;
                        }
                    }
                    self.tries.0.truncate(kept);
                    if goes_back {
                        at = self.values[register + 1];
                    }
                    true
                }
                Step::Refuse(register) => {
                    let height = self.values[registers + register as usize];
                    while self.tries.0.len() > height {
                        if let Some(Try::Value(register, old)) = self.tries.0.pop() {
                            self.values[register as usize] = old;
                        }
                    }
                    false
                }
                Step::Back(count) => {
                    let mut letters = self.text[..at].char_indices();
                    match count {
                        0 => true,
                        _ => match letters.nth_back(count as usize - 1) {
                            Some((before, _)) => {
                                at = before;
                                true
                            }
                            None => false,
                        },
                    }
                }
                Step::Same(group, is_loose) => match self.group(group) {
                    Some((from, to)) => {
                        let (part, rest) = (&self.text[from..to], &self.text[at..]);
                        if !is_loose || rest.starts_with(part) {
                            at += part.len();
                            rest.starts_with(part)
                        } else {
                            let mut letters = rest.chars();
                            let fits = part.chars().all(|a| letters.next().is_some_and(|b| look_same(a, b)));
                            at = if fits { self.text.len() - letters.as_str().len() } else { at };
                            fits
                        }
                    }
                    None => false,
                },
                Step::If(group, other) => {
                    if self.group(group).is_none() {
                        step = other;
                        continue;
                    }
                    true
                }
                Step::Fail => false,
                Step::Done => {
                    if self.has_to_reach.is_none_or(|end| end == at) && self.cant_reach != Some(at) {
                        return Ok(Some(at));
                    }
                    false
                }
            };
            step += 1;
            if !goes_on {
                match self.go_back() {
                    Some(back) => (step, at) = back,
                    None => return Ok(None),
                }
            }
        }
    }

    fn has_more(&self, register: usize, most: u32, at: usize) -> bool {
        (most == ALWAYS || self.values[register] < most as usize) && self.values[register + 1] != at
    }

    fn group(&self, group: u32) -> Option<(usize, usize)> {
        let at = 2 * (group as usize - 1);
        let (from, to) = (self.values[at], self.values[at + 1]);
        (from != NOWHERE && to != NOWHERE && from <= to).then_some((from, to))
    }

    /// Takes a letter as often as possible, or as rarely. Returns where there are enough of them,
    /// and where they end.
    #[inline(always)]
    fn many(&self, one: One, least: u32, most: u32, greed: Greed, start: usize) -> Option<(usize, usize)> {
        let (mut at, mut low) = (start, start);
        let wanted = if greed == Greed::Least { least } else { most };
        if one == One::InLine && wanted == ALWAYS && least < 2 {
            let rest = &self.text.as_bytes()[start..];
            let end = start + find_byte(rest, b'\n').unwrap_or(rest.len());
            let low = start + if least == 0 { 0 } else { self.width(start)? };
            return (low <= end).then_some((low, end));
        }
        let mut count = 0;
        while (count < wanted || wanted == ALWAYS)
            && let Some(width) = self.fits(one, at)
        {
            at += width;
            count += 1;
            if count == least {
                low = at;
            }
        }
        (count >= least).then_some((low, at))
    }
}

fn is_kind(kind: Kind, letter: char) -> bool {
    match kind {
        Kind::Digit => unicode::has(unicode::DECIMAL, letter),
        Kind::Space => is_space(letter),
        Kind::Word => unicode::has(unicode::ALPHA, letter) || unicode::has(unicode::NUMERIC, letter),
    }
}

/// Whether two letters only differ in case.
fn look_same(a: char, b: char) -> bool {
    let lower = |letter: char| {
        let mut all = letter.to_lowercase();
        if let 'İ' = letter { Some('i') } else { all.next() }
    };
    a == b || lower(a) == lower(b)
}

/// How to look for a pattern. These are the bits of `how`.
const AT_START: i64 = 1;
const WHOLE: i64 = 2;
/// The match can't be empty if it starts at the first place.
const NOT_EMPTY: i64 = 4;

/// Finds a pattern between two places, which are offsets in bytes. `into` gets the start and the
/// end of the match and of each group, and the last group that ended.
pub fn find(cx: &mut Context, code: List, text: Text, start: i64, end: i64, how: i64, into: List) -> i64 {
    let code = code.ints(cx);
    let (start, end) = (start as usize, end as usize);
    if start > end {
        return 0;
    }
    let (groups, registers) = pattern::counts(code);
    let count = 2 * groups + 1 + registers;
    let (mut few, mut many) = ([NOWHERE; 32], vec![]);
    let values = match few.get_mut(..count) {
        Some(values) => values,
        None => {
            many.resize(count, NOWHERE);
            &mut many[..]
        }
    };
    let mut search = Search {
        code,
        text: &text.str()[..end],
        values,
        groups,
        tries: cx.tries.take().unwrap_or_default(),
        has_to_reach: (how & WHOLE != 0).then_some(end),
        cant_reach: (how & NOT_EMPTY != 0).then_some(start),
    };
    let mut at = start;
    let found = loop {
        if how & AT_START == 0 {
            let can_start = |&byte: &u8| !byte.is_ascii() || pattern::can_start(code, byte);
            // At the end of the text, only an empty match is possible.
            at += search.text.as_bytes()[at..].iter().position(can_start).unwrap_or(end - at);
        }
        let found = search.from(at);
        search.cant_reach = None;
        match (found, search.width(at)) {
            (Ok(None), Some(width)) if how & AT_START == 0 => at += width,
            (found, _) => break found,
        }
    };
    let found = match found {
        Ok(Some(found)) => found,
        Ok(None) => {
            cx.tries = Some(search.tries);
            return 0;
        }
        Err(NoMemory) => return cx.fail(Failure::OutOfMemory),
    };
    let into = into.numbers_mut(cx);
    (into[0], into[1]) = (at as i64, found as i64);
    for (group, place) in (1..=groups).zip(into[2..].as_chunks_mut::<2>().0) {
        let (from, to) = search.group(group as u32).unwrap_or((NOWHERE, NOWHERE));
        (place[0], place[1]) = (from as i64, to as i64);
    }
    into[2 * groups + 2] = search.values[2 * groups] as i64;
    cx.tries = Some(search.tries);
    1
}

/// Unpacks the code of a pattern that the compiler has read.
pub fn unpack(cx: &mut Context, packed: Text, into: List) {
    let code: Vec<i64> = pattern::unpack(packed.str()).collect();
    fill(cx, into, &code);
}

fn fill(cx: &mut Context, into: List, code: &[i64]) {
    match lists::resize(cx, into, code.len()) {
        true => into.numbers_mut(cx).copy_from_slice(code),
        false => cx.fail(Failure::OutOfMemory),
    }
}

/// Reads a pattern. Returns its flags and the names of its groups, or a problem: -1 and its place,
/// -2 for one without a place, or -3 for a pattern that is too large.
pub fn read(cx: &mut Context, pattern: Text, flags: i64, into: List) -> Ref {
    let text = match pattern::read(pattern.str(), flags as u32) {
        Ok(pattern) => {
            fill(cx, into, &pattern.code());
            format!("{},{}", pattern.flags, pattern.all_names())
        }
        Err(Problem::Wrong(message, Some(at))) => format!("-1,{at},{message}"),
        Err(Problem::Wrong(message, None)) => format!("-2,{message}"),
        Err(Problem::TooLarge) => "-3".into(),
        Err(Problem::Later(what)) => {
            cx.fail_with(Failure::NotYet, format!("{what} is not supported yet"));
            return text::empty();
        }
    };
    text::new(cx, &[&text])
}

/// The part of a text between two offsets in bytes.
pub fn part(cx: &mut Context, text: Text, from: i64, to: i64) -> Ref {
    text::part_of(cx, text, &text.str()[from as usize..to as usize])
}

/// The index of the character that starts at a byte, or the other way round.
pub fn place(cx: &mut Context, text: Text, at: i64, is_byte: i64) -> i64 {
    match (text.is_ascii() || at < 0, is_byte != 0) {
        (true, _) => at,
        (_, true) => characters(&text.str()[..at as usize]) as i64,
        (_, false) => text.byte_of(cx, at as usize) as i64,
    }
}

/// Adds the text of a group to a list, or a tuple with the texts of several groups. For each one,
/// `form` says whether it can be missing.
#[expect(clippy::too_many_arguments)]
pub fn take(cx: &mut Context, text: Text, places: List, first: i64, count: i64, other: Ref, into: List, form: Text) {
    let places = places.ints(cx);
    let form = form.str().as_bytes();
    let chosen = &places[2 * first as usize..][..2 * count as usize];
    if count as usize != form.len() {
        return cx.fail_with(Failure::NotYet, "the pattern has other groups than the types say".into());
    }
    let Some(item) = lists::blank(cx, into) else { return cx.fail(Failure::OutOfMemory) };
    let parts = match item.ty() {
        Type::Value(_) => item.parts(cx),
        // A tuple with many texts is an object of its own.
        Type::Ref(shape) if count > 1 => {
            let tuple = objects::new_empty(cx, shape.0 as usize);
            assert!(item.put_object(cx, tuple), "this is a place for such a tuple");
            new_places(cx, tuple)
        }
        _ => vec![item],
    };
    for ((place, form), to) in chosen.as_chunks::<2>().0.iter().zip(form).zip(parts) {
        let part = match (place[0], other.is_none()) {
            (0.., _) => text::part_of(cx, text, &text.str()[place[0] as usize..place[1] as usize]),
            (_, false) => other.keep(),
            _ if *form == b'n' => continue,
            _ => return cx.fail_with(Failure::NotYet, "a group has no match, but its type is `str`".into()),
        };
        assert!(to.put_object(cx, part), "the library asks for texts");
    }
}
