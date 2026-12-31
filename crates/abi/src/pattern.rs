//! Regular expressions: reading a pattern and turning it into steps. The compiler does this for
//! patterns that are written out, and the runtime for all others.
//!
//! The meaning of a pattern and the messages about wrong ones are those of CPython's
//! `re/_parser.py`.

use alloc::string::{String, ToString};
use alloc::{format, vec, vec::Vec};

pub const IGNORECASE: u32 = 2;
pub const LOCALE: u32 = 4;
pub const MULTILINE: u32 = 8;
pub const DOTALL: u32 = 16;
pub const UNICODE: u32 = 32;
pub const VERBOSE: u32 = 64;
pub const DEBUG: u32 = 128;
pub const ASCII: u32 = 256;

/// How deep groups can be nested. CPython has no limit of its own.
const DEEPEST: usize = 200;
/// No upper limit for a repeat. CPython's `MAXREPEAT` has the same value.
pub const ALWAYS: u32 = u32::MAX;

#[derive(Debug, PartialEq)]
pub enum Problem {
    /// CPython's message, and the index of the letter that it is about.
    Wrong(String, Option<usize>),
    /// The pattern is valid in Python, but not supported.
    Later(&'static str),
    /// Python raises an `OverflowError`.
    TooLarge,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum One {
    Byte(u8),
    Letter(char),
    /// Any letter except a newline.
    InLine,
    Any,
    /// An index in [`Pattern::sets`].
    Set(u32),
}

/// The letters that can be at a place.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Set {
    pub is_not: bool,
    /// Whether the case is ignored. If that isn't limited to ASCII, the ranges have the letters
    /// that [`plain`] gives.
    pub is_loose: bool,
    pub only_ascii: bool,
    pub ascii: u128,
    pub ranges: Vec<(u32, u32)>,
    /// A bit for each [`Kind`] that belongs to the set, and 3 bits higher one for each kind whose
    /// opposite belongs to it.
    pub kinds: u8,
}

/// `\d`, `\s` and `\w`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Digit,
    Space,
    Word,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Start,
    LineStart,
    End,
    /// `$` also matches before a newline at the end of the text.
    LastEnd,
    LineEnd,
    /// Whether the place has to be the edge of a word or must not be one, and whether only ASCII
    /// letters form words.
    Word(bool, bool),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Greed {
    Most,
    Least,
    /// As much as possible, without trying less afterwards.
    All,
}

#[derive(Clone, Debug, PartialEq)]
enum Node {
    One(One),
    At(Place),
    Repeat(u32, u32, Greed, Vec<Node>),
    /// The number of the group, if it has one, and whether the group only matters for reading the
    /// pattern.
    Group(Option<u32>, Vec<Node>, bool),
    Atomic(Vec<Node>),
    Look {
        behind: bool,
        is_not: bool,
        inside: Vec<Node>,
    },
    /// What a group has matched, and whether the case is ignored.
    Same(u32, bool),
    If(u32, Vec<Node>, Vec<Node>),
    Either(Vec<Vec<Node>>),
    Never,
}

/// What to do at a place in a text. A number of a step is an index in [`Pattern::steps`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    One(One),
    At(Place),
    /// Notes the place as the start or the end of a group.
    Mark(u32),
    /// Goes on with the next step, and with this one if that fails.
    Or(u32),
    Go(u32),
    /// The same kind of letter several times, with the least and the most.
    Many(One, u32, u32, Greed),
    /// Starts to count in a register. The register after it holds the last place.
    Count(u32),
    /// Starts the next repetition at `body`, or goes on with the next step.
    Again {
        register: u32,
        least: u32,
        most: u32,
        is_greedy: bool,
        body: u32,
    },
    /// Tries one more repetition after the rest of the pattern didn't match.
    More {
        register: u32,
        most: u32,
        body: u32,
    },
    /// Notes the current place and how many alternatives are left to try.
    Hold(u32),
    /// Drops all alternatives since the `Hold`. If the flag is set, it also goes back to its place.
    Settle(u32, bool),
    /// Fails, and drops all alternatives since the `Hold`.
    Refuse(u32),
    /// Goes back by a number of letters, or fails.
    Back(u32),
    Same(u32, bool),
    /// Goes on if the group has matched, or else jumps to a step.
    If(u32, u32),
    Fail,
    Done,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pattern {
    pub steps: Vec<Step>,
    pub sets: Vec<Set>,
    pub registers: u32,
    pub groups: u32,
    pub names: Vec<(String, u32)>,
    pub flags: u32,
    /// Whether each group takes part in every match. The first is the match itself.
    pub is_sure: Vec<bool>,
    /// The ASCII letters that a match can start with. It can always start with any other letter.
    pub first: u128,
}

type Read<T> = Result<T, Problem>;

struct Reader {
    letters: Vec<char>,
    at: usize,
    sets: Vec<Set>,
    /// The width of each group, or `None` while it is open.
    groups: Vec<Option<(u64, u64)>>,
    names: Vec<(String, u32)>,
    flags: u32,
    /// The number of groups before the lookbehind that is being read.
    behind: Option<usize>,
    /// The numbers of the groups that conditions name, and where in the pattern.
    asked: Vec<(u32, usize)>,
}

/// A letter of the pattern, or a backslash with the letter after it.
type Token = (char, Option<char>);

pub fn read(text: &str, flags: u32) -> Read<Pattern> {
    let mut reader = Reader {
        letters: text.chars().collect(),
        at: 0,
        sets: vec![],
        groups: vec![None],
        names: vec![],
        flags,
        behind: None,
        asked: vec![],
    };
    // `either` reports a single backslash at the end of the pattern when it gets there.
    let nodes = reader.either(flags, 0)?;
    let both = ASCII | UNICODE;
    if reader.flags & DEBUG != 0 {
        return Err(Problem::Later("a pattern with `re.DEBUG`"));
    }
    if reader.flags & LOCALE != 0 {
        return Err(Problem::Wrong("cannot use LOCALE flag with a str pattern".into(), None));
    }
    if reader.flags & both == both {
        return Err(Problem::Wrong("ASCII and UNICODE flags are incompatible".into(), None));
    }
    if reader.next()?.is_some() {
        return Err(reader.wrong("unbalanced parenthesis", 0));
    }
    for &(group, at) in &reader.asked {
        if group as usize >= reader.groups.len() {
            return Err(Problem::Wrong(format!("invalid group reference {group}"), Some(at)));
        }
    }
    let groups = reader.groups.len() as u32 - 1;
    let mut is_sure = vec![false; groups as usize + 1];
    is_sure[0] = true;
    sure(&nodes, &mut is_sure);
    let first = first_of(&nodes, &reader.sets).unwrap_or(u128::MAX);
    let mut writer = Writer { steps: vec![], registers: 0, widths: &reader.groups };
    writer.all(&nodes)?;
    writer.steps.push(Step::Done);
    let (steps, registers) = (writer.steps, writer.registers);
    if registers > u16::MAX as u32 {
        return Err(Problem::Later("a pattern of this size"));
    }
    let flags = if reader.flags & ASCII == 0 { reader.flags | UNICODE } else { reader.flags };
    Ok(Pattern { steps, registers, groups, is_sure, first, flags, sets: reader.sets, names: reader.names })
}

fn is_name(name: &str) -> bool {
    let mut letters = name.chars();
    letters.next().is_some_and(|c| c == '_' || c.is_alphabetic()) && letters.all(|c| c == '_' || c.is_alphanumeric())
}

/// A text as Python writes it in a message.
fn quoted(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') { '"' } else { '\'' };
    let mut all = String::from(quote);
    for letter in text.chars() {
        match letter {
            '\\' => all += "\\\\",
            '\n' => all += "\\n",
            '\t' => all += "\\t",
            '\r' => all += "\\r",
            _ if letter == quote => all.extend(['\\', letter]),
            _ => all.push(letter),
        }
    }
    all.push(quote);
    all
}

fn written((letter, escaped): Token) -> String {
    core::iter::once(letter).chain(escaped).collect()
}

impl Reader {
    fn wrong(&self, message: impl ToString, back: usize) -> Problem {
        Problem::Wrong(message.to_string(), Some(self.at - back))
    }

    /// The next token. CPython always looks one token ahead, and so finds a backslash at the end
    /// early.
    fn next(&self) -> Read<Option<Token>> {
        match self.letters.get(self.at) {
            Some('\\') => match self.letters.get(self.at + 1) {
                Some(&letter) => Ok(Some(('\\', Some(letter)))),
                None => Err(Problem::Wrong("bad escape (end of pattern)".into(), Some(self.at))),
            },
            letter => Ok(letter.map(|&letter| (letter, None))),
        }
    }

    fn get(&mut self) -> Read<Option<Token>> {
        let next = self.next()?;
        self.at += next.map_or(0, |next| 1 + next.1.is_some() as usize);
        self.next()?;
        Ok(next)
    }

    fn is(&self, letter: char) -> bool {
        self.letters.get(self.at) == Some(&letter)
    }

    fn takes(&mut self, letter: char) -> Read<bool> {
        if !self.is(letter) {
            return Ok(false);
        }
        self.get().map(|_| true)
    }

    /// Up to `most` digits of a base.
    fn digits(&mut self, base: u32, most: usize) -> Read<String> {
        let mut all = String::new();
        while all.len() < most
            && let Some(&digit) = self.letters.get(self.at)
            && digit.is_digit(base)
        {
            all.push(digit);
            self.get()?;
        }
        Ok(all)
    }

    fn until(&mut self, end: char) -> Read<String> {
        let mut name = String::new();
        loop {
            match self.get()? {
                None if name.is_empty() => return Err(self.wrong("missing group name", 0)),
                None => {
                    return Err(self.wrong(format!("missing {end}, unterminated name"), name.chars().count()));
                }
                Some((letter, None)) if letter == end => break,
                Some(token) => name += &written(token),
            }
        }
        if name.is_empty() { Err(self.wrong("missing group name", 1)) } else { Ok(name) }
    }

    fn named(&self, name: &str) -> Read<()> {
        if is_name(name) {
            return Ok(());
        }
        let message = format!("bad character in group name {}", quoted(name));
        Err(self.wrong(message, name.chars().count() + 1))
    }

    /// `a|b|c`.
    fn either(&mut self, mut flags: u32, depth: usize) -> Read<Vec<Node>> {
        if depth > DEEPEST {
            return Err(Problem::Later("a pattern with groups that are nested this deeply"));
        }
        let mut all = vec![];
        loop {
            let is_first = depth == 0 && all.is_empty();
            all.push(self.sequence(flags, depth + 1, is_first)?);
            if !self.takes('|')? {
                break;
            }
            if depth == 0 {
                flags = self.flags;
            }
        }
        if all.len() == 1 {
            return Ok(all.pop().expect("there is one"));
        }
        // CPython also takes out what all alternatives start with, and that decides what can be
        // repeated.
        let mut same = vec![];
        while let Some(first) = all[0].first().cloned()
            && all.iter().all(|nodes| nodes.first() == Some(&first))
        {
            all.iter_mut().for_each(|nodes| _ = nodes.remove(0));
            same.push(first);
        }
        same.push(match self.one_of(&all) {
            Some(one) => Node::One(one),
            None => Node::Either(all),
        });
        Ok(same)
    }

    fn sequence(&mut self, mut flags: u32, depth: usize, is_first: bool) -> Read<Vec<Node>> {
        let mut nodes: Vec<Node> = vec![];
        while let Some(token) = self.next()? {
            let (letter, escaped) = token;
            if letter == '|' || letter == ')' {
                break;
            }
            self.get()?;
            if flags & VERBOSE != 0 && escaped.is_none() {
                if matches!(letter, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c') {
                    continue;
                }
                if letter == '#' {
                    while !matches!(self.get()?, None | Some(('\n', None))) {}
                    continue;
                }
            }
            match letter {
                '\\' => {
                    let node = self.escape(token, flags)?;
                    nodes.push(node);
                }
                '[' => {
                    let one = self.set(flags)?;
                    nodes.push(Node::One(one));
                }
                '*' | '+' | '?' | '{' => self.repeat(letter, &mut nodes, flags)?,
                '.' => nodes.push(Node::One(if flags & DOTALL != 0 { One::Any } else { One::InLine })),
                '^' => nodes.push(Node::At(if flags & MULTILINE != 0 { Place::LineStart } else { Place::Start })),
                '$' => nodes.push(Node::At(if flags & MULTILINE != 0 { Place::LineEnd } else { Place::LastEnd })),
                '(' => {
                    let can_be_global = is_first && nodes.is_empty();
                    self.group(&mut nodes, &mut flags, depth, can_be_global)?;
                }
                _ => {
                    let one = self.letter(letter as u32, flags)?;
                    nodes.push(Node::One(one));
                }
            }
        }
        // Dissolves the groups that only matter for reading.
        let mut all = vec![];
        for node in nodes {
            match node {
                Node::Group(None, inside, true) => all.extend(inside),
                node => all.push(node),
            }
        }
        Ok(all)
    }

    fn letter(&mut self, letter: u32, flags: u32) -> Read<One> {
        let known = char::from_u32(letter).ok_or(Problem::Later("half of a surrogate pair in a pattern"))?;
        let has_cases = known.is_alphabetic() && (known.is_ascii() || flags & ASCII == 0);
        if flags & IGNORECASE == 0 || !has_cases {
            return Ok(if known.is_ascii() { One::Byte(known as u8) } else { One::Letter(known) });
        }
        let mut set = Set::new(flags);
        set.add(letter, letter);
        Ok(self.keep(set))
    }

    /// Turns `a|b|[cd]` into `[abcd]`.
    fn one_of(&mut self, all: &[Vec<Node>]) -> Option<One> {
        let mut whole = Set::default();
        for (index, nodes) in all.iter().enumerate() {
            match nodes[..] {
                [Node::One(One::Byte(byte))] => whole.ascii |= 1 << byte,
                [Node::One(One::Letter(letter))] if !whole.is_loose => {
                    whole.ranges.push((letter as u32, letter as u32));
                }
                [Node::One(One::Set(set))] => {
                    let set = &self.sets[set as usize];
                    if set.is_not || index > 0 && set.is_loose != whole.is_loose {
                        return None;
                    }
                    (whole.is_loose, whole.only_ascii) = (set.is_loose, set.only_ascii);
                    whole.ascii |= set.ascii;
                    whole.kinds |= set.kinds;
                    whole.ranges.extend(&set.ranges);
                }
                _ => return None,
            }
        }
        Some(self.keep(whole))
    }

    fn keep(&mut self, set: Set) -> One {
        let place = self.sets.iter().position(|known| *known == set).unwrap_or_else(|| {
            self.sets.push(set);
            self.sets.len() - 1
        });
        One::Set(place as u32)
    }

    /// An escape that means the same inside and outside of a set. The first letter after the
    /// backslash is read already, and digits are left to the caller.
    fn plain_escape(&mut self, letter: char) -> Read<Option<u32>> {
        let size = match letter {
            'a' => return Ok(Some(7)),
            'f' => return Ok(Some(12)),
            'n' => return Ok(Some(10)),
            'r' => return Ok(Some(13)),
            't' => return Ok(Some(9)),
            'v' => return Ok(Some(11)),
            '\\' => return Ok(Some('\\' as u32)),
            'x' => 2,
            'u' => 4,
            'U' => 8,
            'N' => return Err(Problem::Later("`\\N{...}` in a pattern")),
            _ => return Ok(None),
        };
        let digits = self.digits(16, size)?;
        if digits.len() < size {
            return Err(self.wrong(format!("incomplete escape \\{letter}{digits}"), digits.len() + 2));
        }
        let code = u32::from_str_radix(&digits, 16).expect("these are digits");
        if code > 0x10FFFF {
            return Err(self.wrong(format!("bad escape \\{letter}{digits}"), digits.len() + 2));
        }
        Ok(Some(code))
    }

    fn octal(&self, digits: &str) -> Read<u32> {
        let code = u32::from_str_radix(digits, 8).expect("these are digits");
        if code > 0o377 {
            let message = format!("octal escape value \\{digits} outside of range 0-0o377");
            return Err(self.wrong(message, digits.len() + 1));
        }
        Ok(code)
    }

    fn escape(&mut self, token: Token, flags: u32) -> Read<Node> {
        let letter = token.1.expect("something comes after a backslash");
        let only_ascii = flags & ASCII != 0;
        let place = match letter {
            'A' => Some(Place::Start),
            'b' => Some(Place::Word(true, only_ascii)),
            'B' => Some(Place::Word(false, only_ascii)),
            'Z' | 'z' => Some(Place::End),
            _ => None,
        };
        if let Some(place) = place {
            return Ok(Node::At(place));
        }
        if let Some((kind, is_not)) = kind_of(letter) {
            let mut set = Set::default();
            set.add_kind(kind, is_not, only_ascii);
            return Ok(Node::One(self.keep(set)));
        }
        if letter.is_ascii_digit() {
            return self.number(letter, flags);
        }
        let code = match self.plain_escape(letter)? {
            Some(code) => code,
            None if letter.is_ascii_alphabetic() => return Err(self.wrong(format!("bad escape \\{letter}"), 2)),
            None => letter as u32,
        };
        self.letter(code, flags).map(Node::One)
    }

    /// `\12` is a letter or a reference to a group.
    fn number(&mut self, first: char, flags: u32) -> Read<Node> {
        let mut digits = String::from(first);
        if first == '0' {
            digits += &self.digits(8, 2)?;
            let code = self.octal(&digits)?;
            return self.letter(code, flags).map(Node::One);
        }
        digits += &self.digits(10, 1)?;
        let is_octal = |digits: &str| digits.bytes().all(|digit| digit < b'8');
        if digits.len() == 2 && is_octal(&digits) {
            let last = self.digits(8, 1)?;
            if !last.is_empty() {
                let code = self.octal(&(digits + &last))?;
                return self.letter(code, flags).map(Node::One);
            }
        }
        let group: u32 = digits.parse().expect("these are digits");
        if group as usize >= self.groups.len() {
            return Err(self.wrong(format!("invalid group reference {group}"), digits.len()));
        }
        self.refer(group, digits.len() + 1)?;
        Ok(Node::Same(group, flags & IGNORECASE != 0))
    }

    /// Makes sure that a reference to a group is allowed here.
    fn refer(&self, group: u32, back: usize) -> Read<()> {
        if self.groups.get(group as usize).is_some_and(Option::is_none) {
            return Err(self.wrong("cannot refer to an open group", back));
        }
        self.refer_behind(group)
    }

    fn refer_behind(&self, group: u32) -> Read<()> {
        let Some(before) = self.behind else { return Ok(()) };
        if self.groups.get(group as usize).copied().flatten().is_none() {
            return Err(self.wrong("cannot refer to an open group", 0));
        }
        if group as usize >= before {
            return Err(self.wrong("cannot refer to group defined in the same lookbehind subpattern", 0));
        }
        Ok(())
    }

    /// `[...]`.
    fn set(&mut self, flags: u32) -> Read<One> {
        let start = self.at - 1;
        let mut set = Set { is_not: self.takes('^')?, ..Set::new(flags) };
        let open = || Problem::Wrong("unterminated character set".into(), Some(start));
        let (mut count, mut only) = (0, None);
        loop {
            let Some(this) = self.get()? else { return Err(open()) };
            if this == (']', None) && count > 0 {
                break;
            }
            count += 1;
            let first = self.in_set(this)?;
            let mut is_end = false;
            if self.takes('-')? {
                let Some(that) = self.get()? else { return Err(open()) };
                if that == (']', None) {
                    is_end = true;
                } else {
                    let last = self.in_set(that)?;
                    let (Ok(low), Ok(high)) = (first, last) else { return Err(self.bad_range(this, that)) };
                    if high < low {
                        return Err(self.bad_range(this, that));
                    }
                    only = None;
                    count += 1;
                    set.add(low, high);
                    continue;
                }
            }
            match first {
                Ok(letter) => {
                    only = (count == 1 && !is_end).then_some(letter);
                    set.add(letter, letter);
                }
                Err((kind, is_not)) => {
                    only = None;
                    set.add_kind(kind, is_not, flags & ASCII != 0);
                }
            }
            if is_end {
                set.add('-' as u32, '-' as u32);
                break;
            }
        }
        match only {
            Some(letter) if !set.is_not => self.letter(letter, flags),
            _ => Ok(self.keep(set)),
        }
    }

    fn bad_range(&self, this: Token, that: Token) -> Problem {
        // CPython shows only the first two letters of each token, but counts all of them.
        let (this, that) = (written(this), written(that));
        self.wrong(format!("bad character range {this}-{that}"), this.chars().count() + 1 + that.chars().count())
    }

    /// A letter in a set, or a kind of letters.
    fn in_set(&mut self, token: Token) -> Read<Result<u32, (Kind, bool)>> {
        let (letter, Some(escaped)) = token else { return Ok(Ok(token.0 as u32)) };
        _ = letter;
        if let Some(kind) = kind_of(escaped) {
            return Ok(Err(kind));
        }
        if escaped == 'b' {
            return Ok(Ok(8));
        }
        if let Some(code) = self.plain_escape(escaped)? {
            return Ok(Ok(code));
        }
        if escaped.is_digit(8) {
            let digits = String::from(escaped) + &self.digits(8, 2)?;
            return self.octal(&digits).map(Ok);
        }
        if escaped.is_ascii_alphanumeric() {
            return Err(self.wrong(format!("bad escape \\{escaped}"), 2));
        }
        Ok(Ok(escaped as u32))
    }

    fn repeat(&mut self, letter: char, nodes: &mut Vec<Node>, flags: u32) -> Read<()> {
        let here = self.at;
        let (mut least, mut most) = match letter {
            '?' => (0, 1),
            '*' => (0, ALWAYS),
            '+' => (1, ALWAYS),
            _ => (0, ALWAYS),
        };
        if letter == '{' {
            let is_letter = self.is('}');
            let low = if is_letter { String::new() } else { self.digits(10, usize::MAX)? };
            let high = if !is_letter && self.takes(',')? { self.digits(10, usize::MAX)? } else { low.clone() };
            if is_letter || !self.takes('}')? {
                self.at = here;
                let one = self.letter('{' as u32, flags)?;
                nodes.push(Node::One(one));
                return Ok(());
            }
            let count = |digits: &str| match digits.parse::<u32>() {
                Ok(count) if count < ALWAYS => Ok(count),
                _ => Err(Problem::TooLarge),
            };
            if !low.is_empty() {
                least = count(&low)?;
            }
            if !high.is_empty() {
                most = count(&high)?;
                if most < least {
                    return Err(self.wrong("min repeat greater than max repeat", self.at - here));
                }
            }
        }
        let back = self.at - here + 1;
        match nodes.last() {
            None | Some(Node::At(_)) => return Err(self.wrong("nothing to repeat", back)),
            Some(Node::Repeat(..)) => return Err(self.wrong("multiple repeat", back)),
            _ => {}
        }
        let inside = match nodes.pop() {
            Some(Node::Group(None, inside, true)) => inside,
            node => node.into_iter().collect(),
        };
        let greed = match () {
            _ if self.takes('?')? => Greed::Least,
            _ if self.takes('+')? => Greed::All,
            _ => Greed::Most,
        };
        nodes.push(Node::Repeat(least, most, greed, inside));
        Ok(())
    }

    fn close(&mut self, start: usize) -> Read<()> {
        match self.takes(')')? {
            true => Ok(()),
            false => Err(Problem::Wrong("missing ), unterminated subpattern".into(), Some(start))),
        }
    }

    fn group(&mut self, nodes: &mut Vec<Node>, flags: &mut u32, depth: usize, is_first: bool) -> Read<()> {
        let start = self.at - 1;
        let (mut name, mut inner, mut captures, mut is_atomic, mut is_plain) = (None, *flags, true, false, true);
        if self.takes('?')? {
            let end = |reader: &Self| reader.wrong("unexpected end of pattern", 0);
            let Some(token) = self.get()? else { return Err(end(self)) };
            match token.0 {
                'P' => {
                    if self.takes('<')? {
                        let found = self.until('>')?;
                        self.named(&found)?;
                        name = Some(found);
                    } else if self.takes('=')? {
                        let name = self.until(')')?;
                        self.named(&name)?;
                        let (group, back) = (self.find(&name)?, name.chars().count() + 1);
                        self.refer(group, back)?;
                        nodes.push(Node::Same(group, *flags & IGNORECASE != 0));
                        return Ok(());
                    } else {
                        let Some(token) = self.get()? else { return Err(end(self)) };
                        let text = written(token);
                        return Err(self.wrong(format!("unknown extension ?P{text}"), text.chars().count() + 2));
                    }
                }
                ':' => captures = false,
                '#' => loop {
                    match self.get()? {
                        None => {
                            let message = "missing ), unterminated comment";
                            return Err(Problem::Wrong(message.into(), Some(start)));
                        }
                        Some((')', None)) => return Ok(()),
                        _ => {}
                    }
                },
                '=' | '!' | '<' => {
                    let (mut kind, behind) = (token.0, token.0 == '<');
                    let before = self.behind;
                    if behind {
                        let Some(token) = self.get()? else { return Err(end(self)) };
                        if !matches!(token.0, '=' | '!') {
                            let text = written(token);
                            return Err(self.wrong(format!("unknown extension ?<{text}"), text.chars().count() + 2));
                        }
                        kind = token.0;
                        self.behind = before.or(Some(self.groups.len()));
                    }
                    let inside = self.either(*flags, depth)?;
                    self.behind = before;
                    self.close(start)?;
                    nodes.push(match kind == '!' && inside.is_empty() {
                        true => Node::Never,
                        false => Node::Look { behind, is_not: kind == '!', inside },
                    });
                    return Ok(());
                }
                '(' => {
                    nodes.push(self.condition(*flags, depth, start)?);
                    return Ok(());
                }
                '>' => (captures, is_atomic) = (false, true),
                letter if letter == '-' || flag_of(letter).is_some() => {
                    let Some((add, take)) = self.inline_flags(letter)? else {
                        if !is_first {
                            let message = "global flags not at the start of the expression";
                            return Err(Problem::Wrong(message.into(), Some(start)));
                        }
                        *flags |= self.flags;
                        return Ok(());
                    };
                    if add & (ASCII | UNICODE) != 0 {
                        inner &= !(ASCII | UNICODE);
                    }
                    inner = (inner | add) & !take;
                    (captures, is_plain) = (false, add | take == 0);
                }
                _ => {
                    let text = written(token);
                    return Err(self.wrong(format!("unknown extension ?{text}"), text.chars().count() + 1));
                }
            }
        }
        let group = if captures { Some(self.open(name)?) } else { None };
        let inside = self.either(inner, depth)?;
        self.close(start)?;
        if let Some(group) = group {
            self.groups[group as usize] = Some(width(&inside, &self.groups));
        }
        nodes.push(if is_atomic { Node::Atomic(inside) } else { Node::Group(group, inside, is_plain) });
        Ok(())
    }

    fn open(&mut self, name: Option<String>) -> Read<u32> {
        let group = self.groups.len() as u32;
        self.groups.push(None);
        if let Some(name) = name {
            if let Some(known) = self.names.iter().find(|known| known.0 == name) {
                let message =
                    format!("redefinition of group name {} as group {group}; was group {}", quoted(&name), known.1);
                return Err(self.wrong(message, name.chars().count() + 1));
            }
            self.names.push((name, group));
        }
        Ok(group)
    }

    fn find(&self, name: &str) -> Read<u32> {
        let known = self.names.iter().find(|known| known.0 == name);
        let unknown = || self.wrong(format!("unknown group name {}", quoted(name)), name.chars().count() + 1);
        known.map(|known| known.1).ok_or_else(unknown)
    }

    /// `(?(1)yes|no)`.
    fn condition(&mut self, flags: u32, depth: usize, start: usize) -> Read<Node> {
        let name = self.until(')')?;
        let size = name.chars().count();
        let group = if name.bytes().all(|byte| byte.is_ascii_digit()) {
            let group = name.parse::<u32>().unwrap_or(u32::MAX);
            if group == 0 {
                return Err(self.wrong("bad group number", size + 1));
            }
            if group >= 1 << 30 {
                let name = name.trim_start_matches('0');
                return Err(self.wrong(format!("invalid group reference {name}"), size + 1));
            }
            if !self.asked.iter().any(|asked| asked.0 == group) {
                self.asked.push((group, self.at - size - 1));
            }
            group
        } else {
            self.named(&name)?;
            self.find(&name)?
        };
        self.refer_behind(group)?;
        if depth > DEEPEST {
            return Err(Problem::Later("a pattern with groups that are nested this deeply"));
        }
        let yes = self.sequence(flags, depth + 1, false)?;
        let mut no = vec![];
        if self.takes('|')? {
            no = self.sequence(flags, depth + 1, false)?;
            if self.is('|') {
                return Err(self.wrong("conditional backref with more than two branches", 0));
            }
        }
        self.close(start)?;
        Ok(Node::If(group, yes, no))
    }

    /// `(?im)` for the whole pattern, or the flags to add and to remove of `(?i-m:...)`.
    fn inline_flags(&mut self, first: char) -> Read<Option<(u32, u32)>> {
        let types = ASCII | UNICODE | LOCALE;
        let (mut add, mut take, mut letter) = (0, 0, first);
        let unknown = |reader: &Self, token: Token, missing: &str| {
            let message = if token.0.is_alphabetic() { "unknown flag" } else { missing };
            reader.wrong(message, 1 + token.1.is_some() as usize)
        };
        if letter != '-' {
            loop {
                let flag = flag_of(letter).expect("it is one");
                if letter == 'L' {
                    return Err(self.wrong("bad inline flags: cannot use 'L' flag with a str pattern", 0));
                }
                add |= flag;
                if flag & types != 0 && add & types != flag {
                    return Err(self.wrong("bad inline flags: flags 'a', 'u' and 'L' are incompatible", 0));
                }
                let Some(token) = self.get()? else { return Err(self.wrong("missing -, : or )", 0)) };
                letter = token.0;
                if matches!(letter, ')' | '-' | ':') {
                    break;
                }
                if flag_of(letter).is_none() {
                    return Err(unknown(self, token, "missing -, : or )"));
                }
            }
        }
        if letter == ')' {
            self.flags |= add;
            return Ok(None);
        }
        if letter == '-' {
            let Some(token) = self.get()? else { return Err(self.wrong("missing flag", 0)) };
            letter = token.0;
            if flag_of(letter).is_none() {
                return Err(unknown(self, token, "missing flag"));
            }
            loop {
                let flag = flag_of(letter).expect("it is one");
                if flag & types != 0 {
                    return Err(self.wrong("bad inline flags: cannot turn off flags 'a', 'u' and 'L'", 0));
                }
                take |= flag;
                let Some(token) = self.get()? else { return Err(self.wrong("missing :", 0)) };
                letter = token.0;
                if letter == ':' {
                    break;
                }
                if flag_of(letter).is_none() {
                    return Err(unknown(self, token, "missing :"));
                }
            }
        }
        if add & take != 0 {
            return Err(self.wrong("bad inline flags: flag turned on and off", 1));
        }
        Ok(Some((add, take)))
    }
}

fn flag_of(letter: char) -> Option<u32> {
    Some(match letter {
        'i' => IGNORECASE,
        'L' => LOCALE,
        'm' => MULTILINE,
        's' => DOTALL,
        'x' => VERBOSE,
        'a' => ASCII,
        'u' => UNICODE,
        _ => return None,
    })
}

fn kind_of(letter: char) -> Option<(Kind, bool)> {
    Some(match letter {
        'd' => (Kind::Digit, false),
        'D' => (Kind::Digit, true),
        's' => (Kind::Space, false),
        'S' => (Kind::Space, true),
        'w' => (Kind::Word, false),
        'W' => (Kind::Word, true),
        _ => return None,
    })
}

impl Kind {
    pub fn has_ascii(self, byte: u8) -> bool {
        match self {
            Kind::Digit => byte.is_ascii_digit(),
            Kind::Space => matches!(byte, b' ' | 9..=13),
            Kind::Word => byte.is_ascii_alphanumeric() || byte == b'_',
        }
    }

    pub fn bit(self, is_not: bool) -> u8 {
        1 << (self as u8 + 3 * is_not as u8)
    }
}

/// The same letter for all letters that only differ in their case.
pub fn plain(letter: char) -> char {
    let mut lower = letter.to_lowercase();
    let lower = lower.next().unwrap_or(letter);
    let mut upper = lower.to_uppercase();
    match (upper.next(), upper.next()) {
        (Some(upper), None) => upper,
        // The upper case of these letters is several letters, which other letters share.
        _ => match lower {
            '\u{1FD3}' => '\u{390}',
            '\u{1FE3}' => '\u{3B0}',
            '\u{FB05}' => '\u{FB06}',
            _ => lower,
        },
    }
}

impl Set {
    fn new(flags: u32) -> Set {
        Set { is_loose: flags & IGNORECASE != 0, only_ascii: flags & ASCII != 0, ..Set::default() }
    }

    fn add(&mut self, low: u32, high: u32) {
        for letter in low..=high.min(127) {
            self.ascii |= 1 << letter;
            if self.is_loose && (letter as u8).is_ascii_alphabetic() {
                self.ascii |= 1 << (letter ^ 32);
            }
        }
        if high <= 127 {
            return;
        }
        let low = low.max(128);
        if !self.is_loose || self.only_ascii {
            return self.ranges.push((low, high));
        }
        for letter in (low..=high).filter_map(char::from_u32) {
            let letter = plain(letter) as u32;
            match self.ranges.last_mut() {
                _ if letter < 128 => self.ascii |= 1 << letter | 1 << (letter ^ 32),
                Some(last) if (last.0..=last.1 + 1).contains(&letter) => last.1 = last.1.max(letter),
                _ => self.ranges.push((letter, letter)),
            }
        }
    }

    fn add_kind(&mut self, kind: Kind, is_not: bool, only_ascii: bool) {
        // `\s` also matches the four ASCII separators 28 to 31, except with the flag `ASCII`.
        let has = |byte: u8| kind.has_ascii(byte) || kind == Kind::Space && !only_ascii && (28..=31).contains(&byte);
        (0..128).filter(|&byte| has(byte) != is_not).for_each(|byte| self.ascii |= 1 << byte);
        match only_ascii {
            true if is_not => self.ranges.push((128, 0x10FFFF)),
            true => {}
            false => self.kinds |= kind.bit(is_not),
        }
    }
}

/// The least and the most letters that the nodes match.
fn width(nodes: &[Node], groups: &[Option<(u64, u64)>]) -> (u64, u64) {
    let all = |nodes: &[Node]| width(nodes, groups);
    nodes.iter().fold((0, 0), |(least, most): (u64, u64), node| {
        let (low, high) = match node {
            Node::One(_) => (1, 1),
            Node::At(_) | Node::Look { .. } | Node::Never => (0, 0),
            Node::Group(_, inside, _) | Node::Atomic(inside) => all(inside),
            Node::Repeat(few, many, _, inside) => {
                let (low, high) = all(inside);
                (low.saturating_mul(*few as u64), high.saturating_mul(*many as u64))
            }
            Node::Same(group, _) => groups[*group as usize].unwrap_or((0, 0)),
            Node::If(_, yes, no) => {
                let (yes, no) = (all(yes), all(no));
                (yes.0.min(no.0), yes.1.max(no.1))
            }
            Node::Either(choices) => {
                let widths = || choices.iter().map(|nodes| all(nodes));
                (widths().map(|w| w.0).min().unwrap_or(0), widths().map(|w| w.1).max().unwrap_or(0))
            }
        };
        (least.saturating_add(low), most.saturating_add(high))
    })
}

/// Notes the groups that take part in every match.
fn sure(nodes: &[Node], all: &mut [bool]) {
    let both = |one: &[Node], other: &[Node], all: &mut [bool]| {
        let (mut first, mut second) = (vec![false; all.len()], vec![false; all.len()]);
        sure(one, &mut first);
        sure(other, &mut second);
        all.iter_mut().zip(first.iter().zip(&second)).for_each(|(all, (a, b))| *all |= *a && *b);
    };
    for node in nodes {
        match node {
            Node::Group(group, inside, _) => {
                group.iter().for_each(|group| all[*group as usize] = true);
                sure(inside, all);
            }
            Node::Atomic(inside) | Node::Look { is_not: false, inside, .. } => sure(inside, all),
            Node::Repeat(1.., _, _, inside) => sure(inside, all),
            Node::If(_, yes, no) => both(yes, no, all),
            Node::Either(choices) => {
                let mut common = vec![true; all.len()];
                for choice in choices {
                    let mut found = vec![false; all.len()];
                    sure(choice, &mut found);
                    common.iter_mut().zip(found).for_each(|(common, found)| *common &= found);
                }
                all.iter_mut().zip(common).for_each(|(all, common)| *all |= common);
            }
            _ => {}
        }
    }
}

/// The ASCII letters that a match of the nodes can start with. `Err` if the match can be empty:
/// then what follows can come first, too.
fn first_of(nodes: &[Node], sets: &[Set]) -> Result<u128, u128> {
    let mut all = 0;
    for node in nodes {
        let of = match node {
            Node::One(one) => Ok(match *one {
                One::Byte(byte) => 1 << byte,
                One::Letter(_) => 0,
                One::InLine => !(1 << b'\n'),
                One::Any => u128::MAX,
                One::Set(set) => {
                    let set = &sets[set as usize];
                    if set.is_not { !set.ascii } else { set.ascii }
                }
            }),
            Node::At(_) => Err(0),
            Node::Group(_, inside, _) | Node::Atomic(inside) => first_of(inside, sets),
            Node::Repeat(few, _, _, inside) => match first_of(inside, sets) {
                Ok(first) if *few == 0 => Err(first),
                first => first,
            },
            Node::Either(choices) => {
                let choices = choices.iter().map(|choice| first_of(choice, sets));
                let add = |all, one| match (all, one) {
                    (Ok(a), Ok(b)) => Ok(a | b),
                    (Ok(a) | Err(a), Ok(b) | Err(b)) => Err(a | b),
                };
                choices.reduce(add).unwrap_or(Err(0))
            }
            Node::Never => Ok(0),
            // These can be empty, and don't limit what comes after them.
            _ => Err(u128::MAX),
        };
        match of {
            Ok(first) => return Ok(all | first),
            Err(first) => all |= first,
        }
    }
    Err(all)
}

struct Writer<'p> {
    steps: Vec<Step>,
    registers: u32,
    widths: &'p [Option<(u64, u64)>],
}

impl Writer<'_> {
    fn here(&self) -> u32 {
        self.steps.len() as u32
    }

    fn register(&mut self, count: u32) -> u32 {
        self.registers += count;
        self.registers - count
    }

    /// Adds a placeholder for a step that depends on later ones, and returns its index.
    fn later(&mut self) -> usize {
        self.steps.push(Step::Fail);
        self.steps.len() - 1
    }

    fn all(&mut self, nodes: &[Node]) -> Read<()> {
        nodes.iter().try_for_each(|node| self.node(node))
    }

    fn node(&mut self, node: &Node) -> Read<()> {
        match node {
            Node::One(one) => self.steps.push(Step::One(*one)),
            Node::At(place) => self.steps.push(Step::At(*place)),
            Node::Never => self.steps.push(Step::Fail),
            Node::Same(group, is_loose) => self.steps.push(Step::Same(*group, *is_loose)),
            Node::Group(None, inside, _) => self.all(inside)?,
            Node::Group(Some(group), inside, _) => {
                self.steps.push(Step::Mark(2 * group));
                self.all(inside)?;
                self.steps.push(Step::Mark(2 * group + 1));
            }
            Node::Repeat(least, most, greed, inside) => {
                if let [Node::One(one)] = inside[..] {
                    self.steps.push(Step::Many(one, *least, *most, *greed));
                    return Ok(());
                }
                if *greed == Greed::All {
                    // No repetition can be tried in another way.
                    let each = Node::Repeat(*least, *most, Greed::Most, vec![Node::Atomic(inside.clone())]);
                    return self.node(&Node::Atomic(vec![each]));
                }
                self.repeat(*least, *most, *greed == Greed::Most, inside)?;
            }
            Node::Atomic(inside) => {
                let hold = self.register(2);
                self.steps.push(Step::Hold(hold));
                self.all(inside)?;
                self.steps.push(Step::Settle(hold, false));
            }
            Node::Look { behind, is_not, inside } => {
                let hold = self.register(2);
                self.steps.push(Step::Hold(hold));
                let or = is_not.then(|| self.later());
                if *behind {
                    let (least, most) = width(inside, self.widths);
                    if least != most {
                        return Err(Problem::Wrong("look-behind requires fixed-width pattern".into(), None));
                    }
                    let Ok(count) = u32::try_from(least) else {
                        return Err(Problem::Wrong("looks too much behind".into(), None));
                    };
                    self.steps.push(Step::Back(count));
                }
                self.all(inside)?;
                match or {
                    Some(or) => {
                        self.steps.push(Step::Refuse(hold));
                        self.steps[or] = Step::Or(self.here());
                    }
                    None => self.steps.push(Step::Settle(hold, true)),
                }
            }
            Node::If(group, yes, no) => {
                let test = self.later();
                self.all(yes)?;
                let end = (!no.is_empty()).then(|| self.later());
                self.steps[test] = Step::If(*group, self.here());
                self.all(no)?;
                if let Some(end) = end {
                    self.steps[end] = Step::Go(self.here());
                }
            }
            Node::Either(choices) => {
                let mut ends = vec![];
                for (index, choice) in choices.iter().enumerate() {
                    let is_last = index + 1 == choices.len();
                    let or = (!is_last).then(|| self.later());
                    self.all(choice)?;
                    if let Some(or) = or {
                        ends.push(self.later());
                        self.steps[or] = Step::Or(self.here());
                    }
                }
                let end = self.here();
                ends.into_iter().for_each(|at| self.steps[at] = Step::Go(end));
            }
        }
        Ok(())
    }

    fn repeat(&mut self, least: u32, most: u32, is_greedy: bool, inside: &[Node]) -> Read<()> {
        let register = self.register(2);
        self.steps.push(Step::Count(register));
        let start = self.later();
        let body = self.here();
        self.all(inside)?;
        self.steps[start] = Step::Go(self.here());
        self.steps.push(Step::Again { register, least, most, is_greedy, body });
        // An exit that isn't greedy comes back to the step after this one.
        if !is_greedy {
            self.steps.push(Step::Go(self.here() + 2));
            self.steps.push(Step::More { register, most, body });
        }
        Ok(())
    }
}

/// The index of the first step, after the counts and the set of first letters.
const STEPS: usize = 3;

impl Pattern {
    /// The form that the runtime works with: the numbers of groups and registers, the first
    /// letters, two numbers for each step, and the sets.
    pub fn code(&self) -> Vec<i64> {
        let halves = |all: u128| [all as i64, (all >> 64) as i64];
        let mut places = vec![];
        let mut at = STEPS + 2 * self.steps.len();
        let mut sets = vec![];
        for set in &self.sets {
            places.push(at as u32);
            sets.push(
                set.is_not as i64
                    | ((set.is_loose && !set.only_ascii) as i64) << 1
                    | (set.kinds as i64) << 8
                    | (set.ranges.len() as i64) << 32,
            );
            sets.extend(halves(set.ascii));
            sets.extend(set.ranges.iter().map(|&(low, high)| pair(low, high)));
            at = STEPS + 2 * self.steps.len() + sets.len();
        }
        let mut code = vec![pair(self.groups, self.registers)];
        code.extend(halves(self.first));
        code.extend(self.steps.iter().flat_map(|step| step.write(&places)));
        code.extend(sets);
        code
    }

    /// The name of each group, or nothing, as in `year,,day`.
    pub fn all_names(&self) -> String {
        let name = |group| self.names.iter().find(|name| name.1 == group).map_or("", |name| &name.0);
        let names: Vec<&str> = (1..=self.groups).map(name).collect();
        names.join(",")
    }
}

fn pair(low: u32, high: u32) -> i64 {
    (low as u64 | (high as u64) << 32) as i64
}

/// The code as a text, for a pattern that is compiled into a program.
pub fn pack(code: &[i64]) -> String {
    let mut text = String::new();
    for &number in code {
        let mut rest = number as u64;
        while rest > 31 {
            text.push((b'0' + 32 + (rest & 31) as u8) as char);
            rest >>= 5;
        }
        text.push((b'0' + rest as u8) as char);
    }
    text
}

pub fn unpack(text: &str) -> impl Iterator<Item = i64> {
    let mut letters = text.bytes();
    core::iter::from_fn(move || {
        let (mut number, mut shift) = (0u64, 0);
        loop {
            let part = letters.next()? - b'0';
            number |= ((part & 31) as u64) << shift;
            shift += 5;
            if part < 32 {
                return Some(number as i64);
            }
        }
    })
}

/// The numbers of groups and registers.
pub fn counts(code: &[i64]) -> (usize, usize) {
    (code[0] as u32 as usize, (code[0] as u64 >> 32) as usize)
}

/// Whether a match can start with this ASCII letter.
pub fn can_start(code: &[i64], byte: u8) -> bool {
    has_bit(&code[1..3], byte)
}

fn has_bit(halves: &[i64], byte: u8) -> bool {
    halves[(byte >> 6) as usize & 1] >> (byte & 63) & 1 != 0
}

/// Whether the set at this index has a letter. `is` tells whether the letter is of a kind.
pub fn set_has(code: &[i64], place: u32, letter: char, is: impl Fn(Kind, char) -> bool) -> bool {
    let set = &code[place as usize..];
    let is_not = set[0] & 1 != 0;
    if letter.is_ascii() {
        return has_bit(&set[1..3], letter as u8) != is_not;
    }
    let known = if set[0] & 2 != 0 { plain(letter) } else { letter };
    let letter_code = known as u32;
    let count = (set[0] as u64 >> 32) as usize;
    let in_range = |&range: &i64| (range as u32..=(range as u64 >> 32) as u32).contains(&letter_code);
    let has = |kind: Kind| {
        let kinds = (set[0] >> 8) as u8;
        kinds & kind.bit(false) != 0 && is(kind, letter) || kinds & kind.bit(true) != 0 && !is(kind, letter)
    };
    let found = known.is_ascii() && has_bit(&set[1..3], known as u8)
        || set[3..3 + count].iter().any(in_range)
        || [Kind::Digit, Kind::Space, Kind::Word].into_iter().any(has);
    found != is_not
}

impl One {
    fn write(self, sets: &[u32]) -> (u8, u32) {
        match self {
            One::Byte(byte) => (0, byte as u32),
            One::Letter(letter) => (1, letter as u32),
            One::InLine => (2, 0),
            One::Any => (3, 0),
            One::Set(set) => (4, sets[set as usize]),
        }
    }

    #[inline(always)]
    fn read(kind: u8, value: u32) -> One {
        match kind {
            0 => One::Byte(value as u8),
            1 => One::Letter(char::from_u32(value).unwrap_or('\0')),
            2 => One::InLine,
            3 => One::Any,
            _ => One::Set(value),
        }
    }
}

const PLACES: [Place; 9] = [
    Place::Start,
    Place::LineStart,
    Place::End,
    Place::LastEnd,
    Place::LineEnd,
    Place::Word(true, false),
    Place::Word(true, true),
    Place::Word(false, false),
    Place::Word(false, true),
];

impl Step {
    /// The first number has the kind of the step (8 bits), a small number (8 bits), a register or a
    /// kind of letter (16 bits), and a value (32 bits). The second one has two more values of 32
    /// bits.
    fn write(self, sets: &[u32]) -> [i64; 2] {
        let all = |kind: u8, small: u8, middle: u32, first: u32, second: u32, third: u32| {
            [pair(kind as u32 | (small as u32) << 8 | middle << 16, first), pair(second, third)]
        };
        match self {
            Step::One(one) => {
                let (kind, value) = one.write(sets);
                all(0, 0, kind as u32, value, 0, 0)
            }
            Step::At(place) => {
                let number = PLACES.iter().position(|known| *known == place).expect("they are all there");
                all(1, number as u8, 0, 0, 0, 0)
            }
            Step::Mark(mark) => all(2, 0, 0, mark, 0, 0),
            Step::Or(step) => all(3, 0, 0, step, 0, 0),
            Step::Go(step) => all(4, 0, 0, step, 0, 0),
            Step::Many(one, least, most, greed) => {
                let (kind, value) = one.write(sets);
                all(5, greed as u8, kind as u32, value, least, most)
            }
            Step::Count(register) => all(6, 0, register, 0, 0, 0),
            Step::Again { register, least, most, is_greedy, body } => {
                all(7, is_greedy as u8, register, body, least, most)
            }
            Step::More { register, most, body } => all(8, 0, register, body, 0, most),
            Step::Hold(register) => all(9, 0, register, 0, 0, 0),
            Step::Settle(register, goes_back) => all(10, goes_back as u8, register, 0, 0, 0),
            Step::Refuse(register) => all(11, 0, register, 0, 0, 0),
            Step::Back(count) => all(12, 0, 0, count, 0, 0),
            Step::Same(group, is_loose) => all(13, is_loose as u8, 0, group, 0, 0),
            Step::If(group, step) => all(14, 0, 0, group, step, 0),
            Step::Fail => all(15, 0, 0, 0, 0, 0),
            Step::Done => all(16, 0, 0, 0, 0, 0),
        }
    }

    #[inline(always)]
    pub fn read(code: &[i64], step: u32) -> Step {
        let at = STEPS + 2 * step as usize;
        let (a, b) = (code[at] as u64, code[at + 1] as u64);
        let (small, middle, value) = ((a >> 8) as u8, (a >> 16) as u16, (a >> 32) as u32);
        let (register, second, third) = (middle as u32, b as u32, (b >> 32) as u32);
        match a as u8 {
            0 => Step::One(One::read(middle as u8, value)),
            1 => Step::At(PLACES[small as usize]),
            2 => Step::Mark(value),
            3 => Step::Or(value),
            4 => Step::Go(value),
            5 => {
                let greed = [Greed::Most, Greed::Least, Greed::All][small as usize];
                Step::Many(One::read(middle as u8, value), second, third, greed)
            }
            6 => Step::Count(register),
            7 => Step::Again { register, least: second, most: third, is_greedy: small != 0, body: value },
            8 => Step::More { register, most: third, body: value },
            9 => Step::Hold(register),
            10 => Step::Settle(register, small != 0),
            11 => Step::Refuse(register),
            12 => Step::Back(value),
            13 => Step::Same(value, small != 0),
            14 => Step::If(value, second),
            15 => Step::Fail,
            _ => Step::Done,
        }
    }
}
