//! What the module `unicodedata` knows about letters: their properties, what they are made of, and
//! their names. `tests/tools/letters.py` writes the tables and describes them.

use crate::Context;
use crate::objects::Ref;
use crate::text::{self, Text};
use alloc::{format, string::String, vec, vec::Vec};

static LETTERS: &[u8] = include_bytes!("letters.bin");
static NAMES: &[u8] = include_bytes!("names.bin");

/// The sections of `LETTERS` that come after those for each of the two versions of Unicode.
const PER_VERSION: usize = 6;
const CATEGORY: usize = 0;
const FLAGS: usize = 3;
const NUMBERS: usize = 4;
const VALUES: usize = 5;
const COMBINING: usize = 12;
const BREAK: usize = 13;
const CONJUNCT: usize = 14;
const BLOCK: usize = 15;
const BLOCKS: usize = 16;
const MADE: usize = 17;
const PARTS: usize = 18;
const PAIRS: usize = 19;
const CHANGED: usize = 20;

const UNASSIGNED: u32 = 16;
const TAGS: &str = " <noBreak> <compat> <super> <fraction> <medial> <initial> <isolated> <final> <font> <sub> <circle> \
    <square> <vertical> <wide> <narrow> <small>";

/// A list of numbers in one of the files.
#[derive(Clone, Copy)]
struct Table(&'static [u8]);

impl Table {
    fn of(file: &'static [u8], section: usize) -> Table {
        let sections = Table(file).get(0) as usize;
        let start =
            |section: usize| if section < sections { Table(file).get(section) as usize * 4 } else { file.len() };
        Table(&file[start(section)..start(section + 1)])
    }

    fn get(self, index: usize) -> u32 {
        self.0[4 * index..].first_chunk().map_or(0, |bytes| u32::from_le_bytes(*bytes))
    }

    fn len(self) -> usize {
        self.0.len() / 4
    }

    /// The number of entries of this size that `is_before` is true for. Those come first.
    fn count(self, size: usize, is_before: impl Fn(u32) -> bool) -> usize {
        let (mut low, mut high) = (0, self.len() / size);
        while low < high {
            let middle = (low + high) / 2;
            if is_before(self.get(middle * size)) { low = middle + 1 } else { high = middle }
        }
        low
    }

    /// The range that a letter is in: its start and its value. That is 0 before the first range.
    fn range(self, code: u32) -> (u32, u32) {
        let place = self.count(1, |range| range >> 11 <= code).checked_sub(1);
        place.map_or((0, 0), |place| (self.get(place) >> 11, self.get(place) & 0x7FF))
    }

    /// The text of a section, without what fills it up.
    fn text(self) -> &'static str {
        let end = self.0.iter().rposition(|&byte| byte != 0).map_or(0, |last| last + 1);
        core::str::from_utf8(&self.0[..end]).unwrap_or_default()
    }
}

fn letters(section: usize) -> Table {
    Table::of(LETTERS, section)
}

fn value(section: usize, letter: char) -> u32 {
    letters(section).range(letter as u32).1
}

/// The value of a letter in one of the sections with ranges.
pub fn property(_: &mut Context, code: i64, section: i64) -> i64 {
    letters(section as usize).range(code as u32).1.into()
}

/// The numeric value of a letter, or one that isn't a number. `kind` is 2 for decimal digits, 1 for
/// all digits, and 0 for all numbers.
pub fn number(_: &mut Context, code: i64, is_old: i64, kind: i64) -> f64 {
    let version = PER_VERSION * is_old as usize;
    let (start, value) = letters(NUMBERS + version).range(code as u32);
    let Some(place) = value.checked_sub(1) else { return f64::NAN };
    let part = |index: u32| letters(VALUES + version).get((4 * place + index) as usize);
    if part(3) < [0, 1, 2][kind as usize] {
        return f64::NAN;
    }
    let above = f64::from(part(0) as i32) + f64::from(code as u32 - start);
    (0..part(1)).fold(above, |number, _| number * 10.0) / f64::from(part(2))
}

pub fn block(cx: &mut Context, code: i64) -> Ref {
    let index = letters(BLOCK).range(code as u32).1;
    text::new(cx, &[letters(BLOCKS).text().split('\n').nth(index as usize).unwrap_or_default()])
}

const HANGUL: u32 = 0xAC00;
const HANGUL_PARTS: [u32; 3] = [0x1100, 0x1161, 0x11A7];
const HANGUL_COUNTS: [u32; 3] = [19, 21, 28];

/// The places of the parts of a Korean syllable. The last one is 0 if there are only two.
fn syllable(code: u32) -> Option<[u32; 3]> {
    let [first, second, third] = HANGUL_COUNTS;
    let index = code.checked_sub(HANGUL).filter(|&index| index < first * second * third)?;
    Some([index / (second * third), index / third % second, index % third])
}

/// The tag of what a letter is made of, and the parts.
fn made_of(code: u32) -> Option<(u32, Vec<u32>)> {
    if let Some(places) = syllable(code) {
        let count = if places[2] == 0 { 2 } else { 3 };
        return Some((0, (0..count).map(|index| HANGUL_PARTS[index] + places[index]).collect()));
    }
    let made = letters(MADE);
    let index = made.count(2, |entry| entry >> 11 < code);
    let entry = (2 * index < made.len()).then(|| made.get(2 * index)).filter(|entry| entry >> 11 == code)?;
    let start = made.get(2 * index + 1) as usize;
    let parts = letters(PARTS);
    Some((entry >> 5 & 63, (start..start + (entry & 31) as usize).map(|part| parts.get(part)).collect()))
}

/// What a letter is made of, as `unicodedata` shows it.
pub fn decomposition(cx: &mut Context, code: i64) -> Ref {
    let Some((tag, parts)) = made_of(code as u32) else { return text::empty() };
    let mut out = String::from(TAGS.split(' ').nth(tag as usize).unwrap_or_default());
    for part in parts {
        let space = if out.is_empty() { "" } else { " " };
        out += &format!("{space}{part:04X}");
    }
    text::new(cx, &[&out])
}

/// Adds the parts of a letter, and the parts of those.
fn take_apart(code: u32, is_loose: bool, is_old: bool, out: &mut Vec<(u32, u32)>) {
    if is_old {
        if letters(CATEGORY + PER_VERSION).range(code).1 == UNASSIGNED {
            return out.push((code, letters(COMBINING).range(code).1));
        }
        let changed = letters(CHANGED);
        if let Some(index) = (0..changed.len() / 2).find(|&index| changed.get(2 * index) == code) {
            return out.push((changed.get(2 * index + 1), 0));
        }
    }
    match made_of(code) {
        Some((tag, parts)) if tag == 0 || is_loose => {
            parts.into_iter().for_each(|part| take_apart(part, is_loose, is_old, out));
        }
        _ => out.push((code, letters(COMBINING).range(code).1)),
    }
}

/// The letter that two others make together.
fn together(first: u32, second: u32) -> Option<u32> {
    let place = |code: u32, part: usize| code.checked_sub(HANGUL_PARTS[part]).filter(|&at| at < HANGUL_COUNTS[part]);
    if let (Some(first), Some(second)) = (place(first, 0), place(second, 1)) {
        return Some(HANGUL + (first * HANGUL_COUNTS[1] + second) * HANGUL_COUNTS[2]);
    }
    if let (Some([_, _, 0]), Some(third @ 1..)) = (syllable(first), place(second, 2)) {
        return Some(first + third);
    }
    let pairs = letters(PAIRS);
    let start = pairs.count(3, |other| other < first);
    (start..pairs.len() / 3)
        .take_while(|index| pairs.get(3 * index) == first)
        .find(|index| pairs.get(3 * index + 1) == second)
        .map(|index| pairs.get(3 * index + 2))
}

/// One of the four normal forms of a text: composed or not, and then the same with letters that only
/// look alike. The old version of Unicode has 4 more.
pub fn normal(cx: &mut Context, given: Text, form: i64) -> Ref {
    let (is_apart, is_loose, is_old) = (form & 1 != 0, form & 2 != 0, form & 4 != 0);
    let first_changed = if is_loose {
        '\u{a0}'
    } else if is_apart {
        '\u{c0}'
    } else {
        '\u{300}'
    };
    if given.str().chars().all(|letter| letter < first_changed) {
        return given.object().keep();
    }
    let mut parts = vec![];
    given.str().chars().for_each(|letter| take_apart(letter as u32, is_loose, is_old, &mut parts));
    // Marks come in the order of their classes.
    for marks in parts.split_mut(|part| part.1 == 0) {
        marks.sort_by_key(|mark| mark.1);
    }
    let mut out: Vec<(u32, u32)> = Vec::with_capacity(parts.len());
    // The place of the letter that marks can join.
    let mut base = None;
    for (code, class) in parts {
        if let Some(place) = base.filter(|_| !is_apart) {
            let last: (u32, u32) = out[out.len() - 1];
            // Another mark of the same class is in between, or a letter that stays.
            let is_free = out.len() - 1 == place || last.1 != 0 && last.1 < class;
            if is_free && let Some(joined) = together(out[place].0, code) {
                out[place].0 = joined;
                continue;
            }
        }
        if class == 0 {
            base = Some(out.len());
        }
        out.push((code, class));
    }
    let out: String = out.into_iter().filter_map(|(code, _)| char::from_u32(code)).collect();
    text::new(cx, &[&out])
}

/// Where each cluster of letters ends that a person sees as one, as numbers with spaces between.
pub fn clusters(cx: &mut Context, given: Text) -> Ref {
    const PREPEND: u32 = 1;
    const CR: u32 = 2;
    const LF: u32 = 3;
    const CONTROL: u32 = 4;
    const EXTEND: u32 = 5;
    const FLAG: u32 = 6;
    const SPACING: u32 = 7;
    const L: u32 = 8;
    const V: u32 = 9;
    const T: u32 = 10;
    const LV: u32 = 11;
    const LVT: u32 = 12;
    const JOINER: u32 = 13;
    const LINKER: u32 = 1;
    const CONSONANT: u32 = 2;
    let mut out = String::new();
    let mut last = None;
    // How many flags came right before, whether there is a picture before the last marks, whether a
    // joiner came after it, and whether there is a consonant, or also something that links it.
    let (mut flags, mut is_picture, mut is_joined, mut link) = (0, false, false, 0);
    for (index, letter) in given.str().chars().enumerate() {
        let (kind, conjunct) = (value(BREAK, letter), value(CONJUNCT, letter));
        let is_pictographic = value(FLAGS, letter) & 2 != 0;
        if let Some(before) = last {
            let stays = match (before, kind) {
                (CR, LF) => true,
                (CR | LF | CONTROL, _) | (_, CR | LF | CONTROL) => false,
                (L, L | V | LV | LVT) | (LV | V, V | T) | (LVT | T, T) => true,
                (_, EXTEND | JOINER | SPACING) | (PREPEND, _) => true,
                (FLAG, FLAG) => flags % 2 == 1,
                _ => link == 2 && conjunct == CONSONANT || is_joined && is_pictographic,
            };
            if !stays {
                out += &format!("{index} ");
            }
        }
        flags = if kind == FLAG { flags + 1 } else { 0 };
        is_joined = is_picture && kind == JOINER;
        is_picture = is_pictographic || is_picture && kind == EXTEND;
        link = match conjunct {
            CONSONANT => 1,
            0 => 0,
            LINKER if link > 0 => 2,
            _ => link,
        };
        last = Some(kind);
    }
    if last.is_some() {
        out += &format!("{}", given.length());
    }
    text::new(cx, &[&out])
}

/// The sections of `NAMES`.
const NUMBERED: usize = 0;
const PREFIXES: usize = 1;
const WORD_PLACES: usize = 2;
const WORDS: usize = 3;
const NAME_PLACES: usize = 4;
const LETTER_NAMES: usize = 5;
const OTHER_NAMES: usize = 6;
const LINE_NAMES: usize = 7;

const SYLLABLES: &str = "HANGUL SYLLABLE ";
const SYLLABLE_PARTS: [&str; 3] = [
    "G GG N D DD R M B BB S SS  J JJ C K T P H",
    "A AE YA YAE EO E YEO YE O WA WAE OE YO U WEO WE WI YU EU YI I",
    " G GG GS N NJ NH D L LG LM LB LS LT LP LH M B BS S SS NG J C K T P H",
];

/// The names of one group of 32 letters, with their numbers.
struct Group {
    code: u32,
    left: &'static [u8],
}

impl Group {
    fn all() -> impl Iterator<Item = Group> {
        let places = Table::of(NAMES, NAME_PLACES);
        (0..places.len() / 2).map(Group::at)
    }

    fn at(index: usize) -> Group {
        let (places, names) = (Table::of(NAMES, NAME_PLACES), Table::of(NAMES, LETTER_NAMES).0);
        let start = |index: usize| places.get(2 * index + 1) as usize;
        let end = if 2 * index + 2 < places.len() { start(index + 1) } else { names.len() };
        Group { code: places.get(2 * index), left: &names[start(index)..end] }
    }
}

impl Iterator for Group {
    type Item = (u32, &'static [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        // What fills up the section at its end has the length 0.
        let (&first, mut rest) = self.left.split_first().filter(|(first, _)| **first >= 8)?;
        let mut gap = u32::from(first & 7);
        if gap == 7 {
            let (bytes, more) = rest.split_at(3);
            gap = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]);
            rest = more;
        }
        self.code += gap;
        let (name, left) = rest.split_at(usize::from(first >> 3));
        self.left = left;
        Some((self.code, name))
    }
}

/// The words of a name.
fn spelled(mut name: &[u8]) -> String {
    let (places, words) = (Table::of(NAMES, WORD_PLACES), Table::of(NAMES, WORDS).text());
    let mut out = String::new();
    while let Some((&first, rest)) = name.split_first() {
        name = rest;
        let mut word = usize::from(first);
        if word >= 128 {
            word = 128 + (word - 128) * 256 + usize::from(name[0]);
            name = &name[1..];
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out += words[places.get(word / 32) as usize..].split(' ').nth(word % 32).unwrap_or_default();
    }
    out
}

/// The name of a letter, or nothing if it has none.
pub fn name(cx: &mut Context, code: i64) -> Ref {
    let code = code as u32;
    let mut out = String::new();
    let numbered = Table::of(NAMES, NUMBERED);
    let range = numbered.count(3, |start| start <= code).wrapping_sub(1);
    if let Some(places) = syllable(code) {
        out += SYLLABLES;
        places.iter().zip(SYLLABLE_PARTS).for_each(|(&place, parts)| {
            out += parts.split(' ').nth(place as usize).unwrap_or_default();
        });
    } else if range != usize::MAX && code <= numbered.get(3 * range + 1) {
        let prefix = Table::of(NAMES, PREFIXES).text().split('\n').nth(numbered.get(3 * range + 2) as usize);
        out = format!("{}{code:X}", prefix.unwrap_or_default());
    } else {
        let group = Table::of(NAMES, NAME_PLACES).count(2, |start| start <= code).wrapping_sub(1);
        if group != usize::MAX
            && let Some((_, name)) = Group::at(group).find(|name| name.0 == code)
        {
            out = spelled(name);
        }
    }
    text::new(cx, &[&out])
}

/// The letter with a name, or nothing. Some names stand for several letters.
pub fn called(cx: &mut Context, name: Text) -> Ref {
    let name = name.str().to_ascii_uppercase();
    match letter_called(&name) {
        Some(code) => text::letter(cx, code.into()),
        None => {
            let is_same = |line: &&str| line.split_once('=').is_some_and(|(other, _)| other == name);
            let found = Table::of(NAMES, OTHER_NAMES).text().split('\n').find(is_same);
            let is_line =
                !name.is_empty() && Table::of(NAMES, LINE_NAMES).text().split('\n').any(|other| other == name);
            let found = if is_line { "\n" } else { found.map_or("", |line| &line[name.len() + 1..]) };
            text::new(cx, &[found])
        }
    }
}

fn letter_called(name: &str) -> Option<u32> {
    if let Some(parts) = name.strip_prefix(SYLLABLES) {
        let mut all = (HANGUL..).map_while(|code| Some((code, syllable(code)?)));
        let part = |places: [u32; 3], index: usize| SYLLABLE_PARTS[index].split(' ').nth(places[index] as usize);
        return all.find_map(|(code, places)| {
            let rest = parts.strip_prefix(part(places, 0)?)?.strip_prefix(part(places, 1)?)?;
            (rest == part(places, 2)?).then_some(code)
        });
    }
    let numbered = Table::of(NAMES, NUMBERED);
    for (index, prefix) in Table::of(NAMES, PREFIXES).text().lines().enumerate() {
        if let Some(digits) = name.strip_prefix(prefix)
            && let Ok(code) = u32::from_str_radix(digits, 16)
            && format!("{code:X}") == digits
        {
            let ranges = (0..numbered.len() / 3).map(|range| [0, 1, 2].map(|part| numbered.get(3 * range + part)));
            let is_there = |[start, end, prefix]: [u32; 3]| (start..=end).contains(&code) && prefix as usize == index;
            return ranges.into_iter().any(is_there).then_some(code);
        }
    }
    let words = Table::of(NAMES, WORDS).text();
    let mut wanted = vec![];
    for word in name.split(' ') {
        let index = words.split(' ').position(|other| other == word && !word.is_empty())?;
        match index.checked_sub(128) {
            None => wanted.push(index as u8),
            Some(index) => wanted.extend([128 + (index >> 8) as u8, index as u8]),
        }
    }
    Group::all().flatten().find(|(_, name)| *name == wanted).map(|(code, _)| code)
}
