//! Encodings of text other than UTF-8, ASCII and Latin-1, which the library knows itself.

mod tables;

use crate::lists::List;
use crate::objects::Ref;
use crate::text::{self, Text};
use crate::{Context, bytes};
use alloc::{format, string::String, vec::Vec};
use tables::{LATER, LETTERS, NAMES, ODD};
use typhon_abi::Failure;

/// What `encoding` returns for a name that means no encoding, and for one of something else than text.
const UNKNOWN: i64 = -1;
const NO_TEXT: i64 = -2;

/// The letter at the start that says how the bytes of each number are ordered.
const MARK: char = '\u{feff}';
const LOST: &str = "\u{fffd}";

/// An encoding, by its place in the list of names.
#[derive(Clone, Copy)]
enum Codec {
    /// Units of two or four bytes. The first byte is the lowest one, unless a mark says otherwise.
    Units {
        size: usize,
        is_big: bool,
        has_mark: bool,
    },
    /// `\u20ac`, and other escapes too if it isn't raw.
    Escapes {
        is_raw: bool,
    },
    Bytes(&'static [u16; 128]),
}

/// Bytes that mean nothing: how many there are, and what is wrong with them. None means that they
/// could mean something, but this can't read it.
type Wrong = (usize, &'static str);

impl Codec {
    fn new(number: i64) -> Codec {
        match number {
            4..10 => {
                let (size, order) = (if number < 7 { 2 } else { 4 }, (number - 4) % 3);
                Codec::Units { size, is_big: order == 2, has_mark: order == 0 }
            }
            10 | 11 => Codec::Escapes { is_raw: number == 11 },
            _ => Codec::Bytes(&LETTERS[number as usize - 12]),
        }
    }

    /// Reads the mark if there has to be one. Returns how long it is.
    fn begin(&mut self, data: &[u8]) -> usize {
        let Codec::Units { size, is_big, has_mark: true } = self else { return 0 };
        for order in [false, true] {
            if data.get(..*size).is_some_and(|first| number(first, order) == MARK as u32) {
                *is_big = order;
                return *size;
            }
        }
        0
    }

    fn name(self) -> &'static str {
        match self {
            Codec::Units { size: 2, is_big: false, .. } => "utf-16-le",
            Codec::Units { size: 2, .. } => "utf-16-be",
            Codec::Units { is_big: false, .. } => "utf-32-le",
            Codec::Units { .. } => "utf-32-be",
            Codec::Escapes { is_raw: false } => "unicodeescape",
            Codec::Escapes { is_raw: true } => "rawunicodeescape",
            Codec::Bytes(_) => "charmap",
        }
    }

    /// Adds a letter to `all`, if it can.
    fn write(self, letter: char, all: &mut Vec<u8>) -> bool {
        match self {
            Codec::Units { size: 2, is_big, .. } => {
                for unit in letter.encode_utf16(&mut [0; 2]) {
                    all.extend(if is_big { unit.to_be_bytes() } else { unit.to_le_bytes() });
                }
            }
            Codec::Units { is_big, .. } => {
                let letter = letter as u32;
                all.extend(if is_big { letter.to_be_bytes() } else { letter.to_le_bytes() });
            }
            Codec::Escapes { is_raw } => escape(letter, is_raw, all),
            Codec::Bytes(_) if letter.is_ascii() => all.push(letter as u8),
            Codec::Bytes(table) => {
                let place = table.iter().position(|&own| u32::from(own) == letter as u32);
                all.extend(place.map(|place| place as u8 + 128));
                return place.is_some();
            }
        }
        true
    }

    /// Reads one letter at a place, or none for `\` at the end of a line. Returns how many bytes it
    /// has.
    fn read(self, all: &[u8], at: usize) -> Result<(usize, Option<u32>), Wrong> {
        let data = &all[at..];
        match self {
            Codec::Units { size, .. } if data.len() < size => Err((data.len(), "truncated data")),
            Codec::Units { size: 2, is_big, .. } => match number(&data[..2], is_big) {
                first @ 0xD800..0xDC00 => match data.get(2..4).map(|next| number(next, is_big)) {
                    Some(second @ 0xDC00..0xE000) => {
                        Ok((4, Some(0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00))))
                    }
                    Some(_) => Err((2, "illegal UTF-16 surrogate")),
                    None => Err((data.len(), "unexpected end of data")),
                },
                0xDC00..0xE000 => Err((2, "illegal encoding")),
                letter => Ok((2, Some(letter))),
            },
            Codec::Units { is_big, .. } => match number(&data[..4], is_big) {
                0xD800..0xE000 => Err((4, "code point in surrogate code point range(0xd800, 0xe000)")),
                0x110000.. => Err((4, "code point not in range(0x110000)")),
                letter => Ok((4, Some(letter))),
            },
            Codec::Escapes { is_raw } => match data {
                // One that belongs to another in front of it starts nothing.
                [b'\\', ..] if is_raw && all[..at].iter().rev().take_while(|&&byte| byte == b'\\').count() % 2 == 1 => {
                    Ok((1, Some('\\' as u32)))
                }
                [b'\\', rest @ ..] => escaped(rest, is_raw).map(|(size, letter)| (size + 1, letter)),
                _ => Ok((1, Some(data[0].into()))),
            },
            Codec::Bytes(table) => match data[0] {
                byte @ ..128 => Ok((1, Some(byte.into()))),
                byte => match table[byte as usize - 128] {
                    0 => Err((1, "character maps to <undefined>")),
                    letter => Ok((1, Some(letter.into()))),
                },
            },
        }
    }
}

fn number(unit: &[u8], is_big: bool) -> u32 {
    let add = |sum: u32, &byte: &u8| sum << 8 | u32::from(byte);
    if is_big { unit.iter().fold(0, add) } else { unit.iter().rev().fold(0, add) }
}

fn escape(letter: char, is_raw: bool, all: &mut Vec<u8>) {
    let code = letter as u32;
    let text = match letter {
        '\\' if !is_raw => "\\\\".into(),
        '\t' if !is_raw => "\\t".into(),
        '\n' if !is_raw => "\\n".into(),
        '\r' if !is_raw => "\\r".into(),
        ' '..='~' => return all.push(code as u8),
        _ if code < 256 && is_raw => return all.push(code as u8),
        _ if code < 256 => format!("\\x{code:02x}"),
        _ if code < 0x10000 => format!("\\u{code:04x}"),
        _ => format!("\\U{code:08x}"),
    };
    all.extend(text.as_bytes());
}

/// What comes after a `\`. An escape that nobody knows is only that `\`.
fn escaped(data: &[u8], is_raw: bool) -> Result<(usize, Option<u32>), Wrong> {
    let Some(&kind) = data.first().filter(|&&kind| !is_raw || matches!(kind, b'u' | b'U')) else {
        let at_end = Err((1, "\\ at end of string"));
        return if data.is_empty() && !is_raw { at_end } else { Ok((0, Some('\\' as u32))) };
    };
    let plain = |letter: u8| Ok((1, Some(letter.into())));
    let (size, missing) = match kind {
        b'\n' => return Ok((1, None)),
        b'\\' | b'\'' | b'"' => return plain(kind),
        b'a' => return plain(7),
        b'b' => return plain(8),
        b't' => return plain(9),
        b'n' => return plain(10),
        b'v' => return plain(11),
        b'f' => return plain(12),
        b'r' => return plain(13),
        b'0'..=b'7' => {
            let size = data.iter().take(3).take_while(|digit| matches!(digit, b'0'..=b'7')).count();
            let code = data[..size].iter().fold(0, |code, digit| code * 8 + u32::from(digit - b'0'));
            return Ok((size, Some(code)));
        }
        b'x' => (2, "truncated \\xXX escape"),
        b'u' => (4, "truncated \\uXXXX escape"),
        b'U' => (8, "truncated \\UXXXXXXXX escape"),
        b'N' => return Err((0, "the name of a letter in `\\N{...}` is not supported yet")),
        _ => return Ok((0, Some('\\' as u32))),
    };
    let digits = data[1..].iter().take(size).map_while(|&digit| char::from(digit).to_digit(16));
    let (found, code) = digits.fold((0, 0), |(found, code): (usize, u32), digit| (found + 1, code << 4 | digit));
    let too_large = if is_raw { "\\Uxxxxxxxx out of range" } else { "illegal Unicode character" };
    match (found == size, code) {
        (false, _) => Err((found + 2, missing)),
        (true, 0x110000..) => Err((size + 2, too_large)),
        (true, 0xD800..0xE000) => Err((0, "half of a surrogate pair in a text is not supported yet")),
        (true, _) => Ok((size + 1, Some(code))),
    }
}

/// The number of an encoding.
pub fn encoding(cx: &mut Context, name: Text) -> i64 {
    let mut own = String::new();
    // Everything between letters and digits counts as one `_`.
    for part in name.str().split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '.') {
        if !part.is_empty() {
            own += if own.is_empty() { "" } else { "_" };
            own += &part.to_ascii_lowercase();
        }
    }
    let is_in = |names: &str| names.split(' ').any(|name| name == own);
    match NAMES.iter().position(|names| is_in(names)) {
        Some(place) => place as i64,
        None if is_in(ODD) => NO_TEXT,
        None => {
            if is_in(LATER) {
                cx.fail_with(Failure::NotYet, format!("the encoding `{}` is not supported yet", name.str()));
            }
            UNKNOWN
        }
    }
}

/// Where the first letters are that an encoding doesn't have, as `"start end"`, or `""`.
pub fn unfit(cx: &mut Context, text: Text, codec: i64) -> Ref {
    let (codec, mut all) = (Codec::new(codec), Vec::new());
    if !matches!(codec, Codec::Bytes(_)) {
        return text::empty();
    }
    let mut letters = text.str().chars();
    let Some(start) = letters.position(|letter| !codec.write(letter, &mut all)) else { return text::empty() };
    let more = letters.take_while(|&letter| !codec.write(letter, &mut all)).count();
    text::new(cx, &[&format!("{start} {}", start + 1 + more)])
}

/// The bytes of a text. `errors` says what stands for a letter that the encoding doesn't have.
pub fn encode(cx: &mut Context, text: Text, codec: i64, errors: Text) -> Ref {
    let codec = Codec::new(codec);
    let mut all = Vec::with_capacity(text.str().len());
    if let Codec::Units { has_mark: true, .. } = codec {
        codec.write(MARK, &mut all);
    }
    for letter in text.str().chars() {
        if codec.write(letter, &mut all) {
            continue;
        }
        match errors.str() {
            "replace" => all.push(b'?'),
            "backslashreplace" => escape(letter, false, &mut all),
            "xmlcharrefreplace" => all.extend(format!("&#{};", letter as u32).as_bytes()),
            _ => {}
        }
    }
    bytes::new(cx, all.len(), |room| room.copy_from_slice(&all))
}

fn not_yet(cx: &mut Context, message: &str) -> Ref {
    cx.fail_with(Failure::NotYet, message.into());
    Ref::NONE
}

/// Where the first bytes are that mean nothing, as `"start end encoding what is wrong"`, or `""`.
pub fn wrong(cx: &mut Context, data: List, codec: i64) -> Ref {
    let (mut codec, data) = (Codec::new(codec), data.bytes(cx));
    let mut at = codec.begin(data);
    while at < data.len() {
        match codec.read(data, at) {
            Ok((size, _)) => at += size,
            Err((0, message)) => return not_yet(cx, message),
            Err((size, why)) => return text::new(cx, &[&format!("{at} {} {} {why}", at + size, codec.name())]),
        }
    }
    text::empty()
}

/// The text that bytes mean. `errors` says what stands for those that mean nothing.
pub fn decode(cx: &mut Context, data: List, codec: i64, errors: Text) -> Ref {
    let (mut codec, data) = (Codec::new(codec), data.bytes(cx));
    let mut all = String::with_capacity(data.len());
    let mut at = codec.begin(data);
    while at < data.len() {
        let size = match codec.read(data, at) {
            Ok((size, letter)) => {
                all.extend(letter.and_then(char::from_u32));
                size
            }
            Err((0, message)) => return not_yet(cx, message),
            Err((size, _)) => {
                match errors.str() {
                    "replace" => all += LOST,
                    "backslashreplace" => {
                        data[at..at + size].iter().for_each(|byte| all += &format!("\\x{byte:02x}"));
                    }
                    _ => {}
                }
                size
            }
        };
        at += size;
    }
    text::new(cx, &[&all])
}
