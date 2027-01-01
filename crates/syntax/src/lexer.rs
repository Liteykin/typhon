//! Splits source text into tokens, one at a time, as the parser asks for them.
//!
//! Letters, spaces and comments are read 8 bytes at a time, by doing arithmetic on all
//! of them at once inside one register. That works on every processor.

use crate::symbols::mix;
use crate::token::{KEYWORDS, Kind, Token};
use crate::{Sym, Symbols};
use std::borrow::Cow;
use typhon_base::{Diagnostic, Source, Span};

const ONES: u64 = 0x0101_0101_0101_0101;
const HIGH: u64 = 0x8080_8080_8080_8080;

const NEVER_CLOSED: &str = "this string is never closed";

/// Marks each byte of `word` that equals `byte` in its highest bit. Bytes after the first
/// match can be marked by mistake, so only use the lowest mark.
#[inline]
const fn find(word: u64, byte: u8) -> u64 {
    let x = word ^ (ONES * byte as u64);
    x.wrapping_sub(ONES) & !x & HIGH
}

/// Marks each byte that can't be part of a name: not a letter, digit or underscore.
#[inline]
const fn outside_names(word: u64) -> u64 {
    // Adding the distance to 128 carries into the high bit from a limit upward. Clearing
    // the high bits first keeps each sum inside its own byte.
    const fn from(low: u64, limit: u8) -> u64 {
        low + ONES * (128 - limit as u64)
    }
    let low = word & !HIGH;
    let lower = low | (ONES * 0x20);
    let letter = from(lower, b'a') & !from(lower, b'z' + 1);
    let digit = from(low, b'0') & !from(low, b'9' + 1);
    let underscore = !((low ^ (ONES * b'_' as u64)) + !HIGH);
    // Setting 0x20 turns an underscore into 127, which the letters exclude.
    (!(letter | digit | underscore) | word) & HIGH
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Group {
    Other,
    Space,
    Letter,
    Digit,
    Newline,
    Operator,
    Quote,
}

/// The tokens that start with one sign: alone, with `=`, doubled, and doubled with `=`.
#[derive(Clone, Copy)]
struct Signs([Kind; 4]);

const fn tables() -> ([Group; 256], [Signs; 128]) {
    use Kind::*;
    let mut groups = [Group::Other; 256];
    let mut signs = [Signs([Error; 4]); 128];
    let mut byte = 0;
    while byte < 128 {
        groups[byte] = match byte as u8 {
            b' ' | b'\t' | 0x0c => Group::Space,
            b'A'..=b'Z' | b'a'..=b'z' | b'_' => Group::Letter,
            b'0'..=b'9' => Group::Digit,
            b'\n' => Group::Newline,
            b'"' | b'\'' => Group::Quote,
            _ => Group::Other,
        };
        byte += 1;
    }
    let rows: [(u8, [Kind; 4]); 22] = [
        (b'+', [Plus, PlusEq, Error, Error]),
        (b'-', [Minus, MinusEq, Error, Error]),
        (b'*', [Star, StarEq, StarStar, StarStarEq]),
        (b'/', [Slash, SlashEq, SlashSlash, SlashSlashEq]),
        (b'%', [Percent, PercentEq, Error, Error]),
        (b'&', [Amp, AmpEq, Error, Error]),
        (b'|', [Bar, BarEq, Error, Error]),
        (b'^', [Caret, CaretEq, Error, Error]),
        (b'~', [Tilde, Error, Error, Error]),
        (b'@', [At, AtEq, Error, Error]),
        (b'<', [Less, LessEq, LessLess, LessLessEq]),
        (b'>', [Greater, GreaterEq, GreaterGreater, GreaterGreaterEq]),
        (b'=', [Assign, EqEq, Error, Error]),
        (b':', [Colon, Walrus, Error, Error]),
        (b',', [Comma, Error, Error, Error]),
        (b';', [Semicolon, Error, Error, Error]),
        (b'(', [OpenParen, Error, Error, Error]),
        (b')', [CloseParen, Error, Error, Error]),
        (b'[', [OpenBracket, Error, Error, Error]),
        (b']', [CloseBracket, Error, Error, Error]),
        (b'{', [OpenBrace, Error, Error, Error]),
        (b'}', [CloseBrace, Error, Error, Error]),
    ];
    let mut row = 0;
    while row < rows.len() {
        groups[rows[row].0 as usize] = Group::Operator;
        signs[rows[row].0 as usize] = Signs(rows[row].1);
        row += 1;
    }
    (groups, signs)
}

static GROUPS: [Group; 256] = tables().0;
static SIGNS: [Signs; 128] = tables().1;

/// How much of a line is a text in single quotes, with the last quote.
fn end_of_text(line: &str, quote: u8) -> Option<usize> {
    let mut is_escaped = false;
    let end = line.bytes().position(|byte| {
        let is_end = byte == quote && !is_escaped;
        is_escaped = byte == b'\\' && !is_escaped;
        is_end
    });
    end.map(|end| end + 1)
}

/// An f-string that hasn't ended yet.
#[derive(Clone, Copy)]
struct Format {
    /// Where its first quote is.
    quote_at: usize,
    triple: bool,
    raw: bool,
    /// How many brackets were open before it.
    outside: usize,
    /// How many are inside of the braces around this point, or as many as `outside`.
    level: usize,
}

/// A problem in the text. Boxed, because it is rare and large.
type Result<T> = std::result::Result<T, Box<Diagnostic>>;

#[derive(Clone)]
pub struct Lexer<'a> {
    source: &'a Source,
    /// The file and the zero bytes after it. Places in here count from its start, and those that others
    /// get to see count from the start of all files.
    text: &'a str,
    bytes: &'a [u8],
    start: usize,
    at: usize,
    /// Where the text ends and the padding starts.
    end: usize,
    /// The next token is the first one of its line.
    line_start: bool,
    /// Blocks that ended and haven't been reported yet.
    dedents: u32,
    /// Brackets that haven't been closed. Line breaks don't count inside them.
    open: Vec<usize>,
    /// The f-strings around this point.
    formats: Vec<Format>,
    /// The next token is a piece of an f-string.
    in_text: bool,
    /// Each level's width with tabs to multiples of 8, and with tabs as 1.
    /// Python rejects indentation whose meaning depends on the size of a tab.
    indents: Vec<(u32, u32)>,
    /// The same, but levels that ended stay until the next one starts.
    levels: Vec<(u32, u32)>,
    pub problem: Option<Box<Diagnostic>>,
    /// Where a type in quotes ends, while its inside is read.
    limit: usize,
    /// Lines that nobody needs, the first one last.
    left_out: Vec<Span>,
}

/// The parts of a sequence in a pattern.
#[derive(Clone, Copy, Default)]
pub struct Parts {
    pub count: usize,
    pub star: bool,
    pub has_comma: bool,
}

fn is_in_name(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// Where the lexer was before it looked into a string.
pub struct Outside {
    at: u32,
    line_start: bool,
    dedents: u32,
    in_text: bool,
    open: usize,
    limit: usize,
    problem: Option<Box<Diagnostic>>,
}

impl<'a> Lexer<'a> {
    pub fn snippet(&self, span: Span) -> &'a str {
        self.source.snippet(span)
    }

    pub fn text(&self, token: Token) -> &'a str {
        self.source.snippet(Span::new(token.lo, token.hi))
    }

    /// The place among all files of a place in this one.
    #[inline]
    fn outer(&self, at: usize) -> u32 {
        (self.start + at) as u32
    }

    /// The other way round, if it is in this file.
    fn inner(&self, at: u32) -> Option<usize> {
        (at as usize).checked_sub(self.start).filter(|&at| at <= self.end)
    }

    /// Goes to a place, which can be in another file.
    fn go_to(&mut self, at: u32) {
        let (own, text) = self.source.padded(at);
        (self.text, self.bytes) = (text, text.as_bytes());
        (self.start, self.end, self.at) = (own.start, own.len(), at as usize - own.start);
    }

    fn span(&self, lo: usize, hi: usize) -> Span {
        Span::new(self.outer(lo), self.outer(hi))
    }

    /// Whether the line that goes on here ends with a `:`, and has a `case` below it.
    pub fn has_cases(&self, from: u32) -> bool {
        let mut last = 0;
        for (at, byte, depth) in self.skim(from) {
            if byte == b'\n' && depth == 0 {
                let below = self.source.text_after(at).lines().find(|line| {
                    let line = line.trim_start();
                    !line.is_empty() && !line.starts_with('#')
                });
                let after = below.and_then(|line| line.trim_start().strip_prefix("case"));
                return last == b':'
                    && after.is_some_and(|rest| !rest.starts_with(|c| is_in_name(c) || "=.,:)".contains(c)));
            }
            if !byte.is_ascii_whitespace() {
                last = byte;
            }
        }
        false
    }

    /// Whether what follows a name, and maybe more after dots, is a `(`.
    pub fn is_called(&self, from: u32) -> bool {
        let rest = self.source.text_after(from);
        rest.trim_start_matches(|c| is_in_name(c) || c == '.' || c == ' ').starts_with('(')
    }

    /// Whether the bracket that opens here is around what comes after `with`, and not only the
    /// start of it.
    pub fn is_around_all(&self, from: u32) -> bool {
        let end = self.skim(from).find(|&(_, byte, depth)| depth == 0 && byte == b')');
        end.is_none_or(|(at, ..)| {
            let rest = self.source.text_after(at + 1).trim_start_matches([' ', '\t']);
            rest.starts_with([':', ',']) || rest.strip_prefix("as").is_some_and(|rest| !rest.starts_with(is_in_name))
        })
    }

    /// The text up to the end of this line.
    pub fn rest_of_line(&self, from: u32) -> &'a str {
        let rest = self.source.text_after(from);
        rest.split(['\n', ';']).next().unwrap_or(rest)
    }

    /// Where the statement at `from` ends.
    pub fn end_of_statement(&self, from: u32) -> u32 {
        let end = self.skim(from).find(|&(_, byte, depth)| depth == 0 && matches!(byte, b'\n' | b';'));
        end.map_or_else(|| from + self.source.text_after(from).len() as u32, |end| end.0)
    }

    /// Whether only names, `|` and what is in brackets follow in this statement.
    pub fn is_type(&self, from: u32) -> bool {
        let mut last = b'=';
        for (_, byte, depth) in self.skim(from) {
            match byte {
                _ if depth > 0 => {}
                b'\n' | b';' => break,
                b' ' => {}
                b'(' | b'{' => return false,
                // `list[int]` at the start is a type, and `[1, 2]` isn't.
                b'[' if !is_in_name(last as char) => return false,
                b'[' | b']' | b'|' | b'.' => last = byte,
                _ if is_in_name(byte as char) || !byte.is_ascii() => last = byte,
                b'#' => break,
                _ => return false,
            }
        }
        true
    }

    /// What is between here and the end of a sequence in a pattern.
    pub fn parts(&self, from: u32) -> Parts {
        let mut parts = Parts::default();
        let mut is_empty = true;
        let mut before = ' ';
        for (at, byte, depth) in self.skim(from) {
            let is_word = |word: &str| {
                let rest = self.source.text_after(at);
                !is_in_name(before) && rest.strip_prefix(word).is_some_and(|rest| !rest.starts_with(is_in_name))
            };
            // The bracket around it ends, or the pattern does.
            if depth < 0 || depth == 0 && (byte == b':' || is_word("if")) {
                break;
            }
            match byte {
                b',' if depth == 0 => {
                    (parts.has_comma, is_empty) = (true, true);
                    continue;
                }
                b'*' if depth == 0 => parts.star = true,
                _ => {}
            }
            if is_empty && !byte.is_ascii_whitespace() {
                is_empty = false;
                parts.count += 1;
            }
            before = byte as char;
        }
        parts
    }

    /// The text from here on without comments and what is in strings, with how many more
    /// brackets are open than at the start.
    fn skim(&self, from: u32) -> impl Iterator<Item = (u32, u8, i32)> {
        let bytes = self.source.text_after(from).as_bytes();
        let (mut at, mut depth) = (0, 0);
        std::iter::from_fn(move || {
            let here = at;
            let byte = *bytes.get(here)?;
            at += 1;
            match byte {
                b'(' | b'[' | b'{' => {
                    depth += 1;
                    return Some((from + here as u32, byte, depth - 1));
                }
                b')' | b']' | b'}' => depth -= 1,
                b'#' => at = bytes[at..].iter().position(|&b| b == b'\n').map_or(bytes.len(), |end| at + end),
                b'"' | b'\'' => {
                    let is_long = bytes[here..].starts_with(&[byte; 3]);
                    let end = &[byte; 3][..if is_long { 3 } else { 1 }];
                    at = here + end.len();
                    while at < bytes.len() && !bytes[at..].starts_with(end) {
                        at += 1 + (bytes[at] == b'\\') as usize;
                    }
                    at += end.len();
                }
                _ => {}
            }
            Some((from + here as u32, byte, depth))
        })
    }

    /// Starts at the beginning of one of the files.
    pub fn new(source: &'a Source, file: usize) -> Lexer<'a> {
        let mut lexer = Lexer::around(source, source.range(file).start as u32);
        lexer.at = if lexer.text.starts_with('\u{feff}') { 3 } else { 0 };
        lexer.problem = lexer.check_encoding().err();
        lexer
    }

    /// Starts at a line in the middle of a file, and jumps over some of the lines after it.
    pub fn starting_at(source: &'a Source, file: usize, line: u32, left_out: Vec<Span>) -> Lexer<'a> {
        let mut lexer = Lexer { left_out, ..Lexer::new(source, file) };
        lexer.go_to(line);
        lexer.left_out.reverse();
        lexer
    }

    /// The words from `at` on, which is in the middle of a statement.
    pub fn inside(source: &'a Source, at: u32) -> Lexer<'a> {
        let lexer = Lexer::around(source, at);
        // Whoever reads this knows where it ends, and may look at what comes after that.
        Lexer { line_start: false, open: vec![lexer.at; 4], ..lexer }
    }

    /// Starts at a place of the text that is around it.
    fn around(source: &'a Source, at: u32) -> Lexer<'a> {
        let mut lexer = Lexer {
            source,
            text: "",
            bytes: &[],
            start: 0,
            at: 0,
            end: 0,
            line_start: true,
            dedents: 0,
            open: vec![],
            formats: vec![],
            in_text: false,
            indents: vec![(0, 0)],
            levels: vec![(0, 0)],
            problem: None,
            limit: usize::MAX,
            left_out: vec![],
        };
        lexer.go_to(at);
        lexer
    }

    /// Goes on inside of a string or of another place, which can be in another file, up to `hi`.
    pub fn enter(&mut self, lo: u32, hi: u32) -> Outside {
        let at = self.outer(self.at);
        self.go_to(lo);
        let outside = Outside {
            at,
            line_start: std::mem::replace(&mut self.line_start, false),
            dedents: std::mem::replace(&mut self.dedents, 0),
            in_text: std::mem::replace(&mut self.in_text, false),
            open: self.open.len(),
            limit: std::mem::replace(&mut self.limit, hi as usize - self.start),
            problem: self.problem.take(),
        };
        self.open.push(self.at);
        outside
    }

    /// Goes back to where [`Lexer::enter`] was called. What was wrong in there has been told, or it
    /// is after the end of what was read.
    pub fn leave(&mut self, to: Outside) {
        self.go_to(to.at);
        (self.line_start, self.dedents) = (to.line_start, to.dedents);
        (self.in_text, self.limit, self.problem) = (to.in_text, to.limit, to.problem);
        self.open.truncate(to.open);
    }

    /// How many blocks there are around this point, with the file itself.
    pub fn level(&self) -> usize {
        self.indents.len()
    }

    /// Goes to the next line after `at` that can start a statement, when the one at `from` has a
    /// mistake there. Lines with more indentation than that one belong to it. `level` is how
    /// many blocks there are around it.
    #[cold]
    pub fn skip_statement(&mut self, from: u32, at: u32, ends_file: bool, level: usize) {
        self.levels.truncate(level);
        self.go_to(from);
        // The mistake can be in another file, in the type that a name stands for.
        let (from, at) = (self.at, self.inner(at).unwrap_or(self.at));
        let start_of = |at: usize| self.text[..at].rfind('\n').map_or(0, |end| end + 1);
        let width = |line: &str| line.len() - line.trim_start_matches([' ', '\t', '\u{c}']).len();
        let (first, last) = (start_of(from), start_of(at));
        let is_first = self.text[last..at].trim_start().is_empty();
        let most = width(&self.text[first..]);
        // The mistake can come right after a text that started many lines before.
        let (mut line, mut quote) = (first, None);
        while line < last {
            line = self.after_line(line, &mut quote);
        }
        if ends_file {
            line = self.end;
        } else if !is_first || line <= first {
            line = self.after_line(line, &mut quote);
        }
        while line < self.end {
            let rest = &self.text[line..self.end];
            let (code, own) = (rest.trim_start_matches([' ', '\t', '\u{c}']), width(rest));
            let goes_on = ["else", "elif", "except", "finally"].iter().any(|word| {
                own == most
                    && code
                        .strip_prefix(word)
                        .is_some_and(|rest| !rest.starts_with(|c: char| c == '_' || c.is_alphanumeric()))
            });
            let is_code = quote.is_none() && !code.starts_with(['\n', '\r', '#', ')', ']', '}']);
            if is_code && own <= most && !goes_on && self.levels.iter().any(|&(_, narrow)| narrow as usize == own) {
                break;
            }
            line = self.after_line(line, &mut quote);
        }
        self.at = line;
        (self.line_start, self.in_text, self.dedents, self.limit) = (true, false, 0, usize::MAX);
        self.indents.clone_from(&self.levels);
        self.open.clear();
        self.formats.clear();
        self.problem = None;
    }

    /// Whether a mistake is the reason for this token, which can also be one after the last word.
    pub fn is_after_mistake(&self, token: Token) -> bool {
        self.problem.is_some() && (token.kind == Kind::Error || token.lo >= self.outer(self.end))
    }

    fn never_closed(&self, at: usize) -> Box<Diagnostic> {
        let title = format!("this `{}` is never closed", self.bytes[at] as char);
        Box::new(Diagnostic::new("E0101", title, self.span(at, at + 1), "opened here"))
    }

    /// The bracket that is missing its other half, if the statement at `from` is still inside of
    /// one where the line of the next statement starts. That one is at `at`.
    #[cold]
    pub fn open_before(&self, from: u32, at: u32) -> Option<Box<Diagnostic>> {
        let (from, at) = (self.inner(from)?, self.inner(at)?);
        let open = *self.open.iter().rfind(|&&open| open < at)?;
        let line = |at: usize| self.text[..at].rfind('\n').map_or(0, |end| end + 1);
        let width = |at: usize| {
            let before = &self.text[line(at)..at];
            before.trim_start().is_empty().then_some(before.len())
        };
        let is_next = line(open) < line(at) && width(at)? <= width(from)?;
        (is_next && self.bytes[open] != b'"').then(|| self.never_closed(open))
    }

    /// Where the next line starts, and whether that is inside of a text with three quotes.
    fn after_line(&self, line: usize, quote: &mut Option<&'static str>) -> usize {
        let end = self.text[line..self.end].find('\n').map_or(self.end, |size| line + size + 1);
        let mut rest = &self.text[line..end];
        while let Some(at) = rest.find(['"', '\'', '#', '\\']) {
            let (byte, from) = (rest.as_bytes()[at], &rest[at..]);
            let triple = ["\"\"\"", "'''"].into_iter().find(|triple| from.starts_with(triple));
            let size = match (*quote, byte) {
                (_, b'\\') => 1 + from[1..].chars().next().map_or(0, char::len_utf8),
                (Some(open), _) if triple == Some(open) => {
                    *quote = None;
                    3
                }
                (Some(_), _) => 1,
                (None, b'#') => return end,
                (None, _) if triple.is_some() => {
                    *quote = triple;
                    3
                }
                (None, _) => match end_of_text(&from[1..], byte) {
                    Some(size) => 1 + size,
                    None => return end,
                },
            };
            rest = &from[size..];
        }
        end
    }

    /// Whether a text with three quotes starts here. If it has no end, nobody knows where the
    /// next statement is.
    pub fn is_open_text(&self, at: u32) -> bool {
        let text = self.source.text_after(at).trim_start_matches(|c: char| c.is_ascii_alphabetic());
        text.starts_with("\"\"\"") || text.starts_with("'''")
    }

    #[inline]
    fn peek(&self, ahead: usize) -> u8 {
        self.bytes[self.at + ahead]
    }

    #[inline]
    fn word_at(&self, at: usize) -> u64 {
        u64::from_le_bytes(self.bytes[at..at + 8].try_into().expect("8 bytes"))
    }

    #[inline]
    fn token(&self, kind: Kind, lo: usize) -> Token {
        Token { kind, sym: Sym(0), lo: self.outer(lo), hi: self.outer(self.at) }
    }

    /// Whether the next thing is a `(`.
    pub fn is_call(&self) -> bool {
        self.text[self.at..].trim_start_matches(' ').starts_with('(')
    }

    /// The next token. After the end of the file, it is always [`Kind::End`].
    #[inline]
    pub fn next(&mut self, symbols: &mut Symbols<'a>) -> Token {
        if (self.line_start || self.dedents > 0)
            && let Some(token) = self.start_line()
        {
            return token;
        }
        if self.in_text {
            return self.piece();
        }
        // One space between tokens is so common that it isn't worth a decision.
        self.at += (self.peek(0) == b' ') as usize;
        loop {
            let lo = self.at;
            let byte = self.bytes[lo];
            match GROUPS[byte as usize] {
                Group::Space => self.at += 1,
                Group::Letter => return self.word(symbols, lo),
                Group::Operator => return self.operator(lo, byte),
                Group::Newline if lo >= self.limit => return self.token(Kind::End, lo),
                Group::Newline => {
                    self.at += 1;
                    if self.open.is_empty() {
                        self.line_start = true;
                        return Token { hi: self.outer(lo), ..self.token(Kind::Newline, lo) };
                    }
                }
                Group::Digit => return self.number(lo),
                Group::Quote if lo == self.limit => return self.token(Kind::End, lo),
                Group::Quote => return self.string(lo, lo, false),
                Group::Other => {
                    if let Some(token) = self.other(lo, byte) {
                        return token;
                    }
                }
            }
        }
    }

    #[cold]
    fn stop(&mut self, problem: Box<Diagnostic>) -> Token {
        let token = self.token(Kind::Error, self.at);
        (self.at, self.in_text) = (self.end, false);
        // The first problem is the one that matters.
        self.problem.get_or_insert(problem);
        token
    }

    #[cold]
    fn fail(&mut self, title: impl Into<String>, lo: usize, hi: usize, label: &str) -> Token {
        self.stop(Box::new(Diagnostic::new("E0101", title, self.span(lo, hi), label)))
    }

    #[inline]
    fn word(&mut self, symbols: &mut Symbols<'a>, lo: usize) -> Token {
        let word = self.word_at(lo);
        let stop = outside_names(word);
        // Most names have fewer than 8 letters, so one step reads them whole.
        let (start, hash, at) = if stop != 0 {
            let size = stop.trailing_zeros() as usize / 8;
            let word = word & keep(size);
            (word, mix(0, word), lo + size)
        } else {
            let (hash, at) = self.long_word(mix(0, word), lo + 8);
            (word, hash, at)
        };
        self.at = at;
        if at - lo <= 2 && matches!(self.bytes[at], b'"' | b'\'') && at != self.limit {
            return self.prefixed_string(symbols, lo);
        }
        let sym = symbols.intern(&self.text[lo..at], start, hash);
        let kind = KEYWORDS.get(sym.0 as usize).map_or(Kind::Name, |k| k.1);
        Token { kind, sym, lo: self.outer(lo), hi: self.outer(at) }
    }

    /// The rest of a name of 8 letters or more: its hash and its end.
    fn long_word(&self, mut hash: u64, mut at: usize) -> (u64, usize) {
        loop {
            let word = self.word_at(at);
            let stop = outside_names(word);
            if stop != 0 {
                let size = stop.trailing_zeros() as usize / 8;
                return (if size > 0 { mix(hash, word & keep(size)) } else { hash }, at + size);
            }
            hash = mix(hash, word);
            at += 8;
        }
    }

    #[inline]
    fn operator(&mut self, lo: usize, byte: u8) -> Token {
        let signs = SIGNS[byte as usize & 127].0;
        let (second, third) = (self.bytes[lo + 1], self.bytes[lo + 2]);
        let doubled = signs[2] != Kind::Error && second == byte;
        let (slot, size) = match (doubled, if doubled { third } else { second } == b'=') {
            (false, false) => (0, 1),
            (false, true) => (1, 2),
            (true, false) => (2, 2),
            (true, true) => (3, 3),
        };
        let (mut kind, mut size) = (signs[slot], size);
        if kind == Kind::Error {
            (kind, size) = (signs[0], 1);
        }
        if byte == b'-' && second == b'>' {
            (kind, size) = (Kind::Arrow, 2);
        }
        self.at = lo + size;
        if !self.formats.is_empty()
            && let Some(token) = self.end_of_field(lo, byte)
        {
            return token;
        }
        match byte {
            b'(' | b'[' | b'{' => self.open.push(lo),
            b')' | b']' | b'}' => {
                let open = self.open.pop();
                let wanted = if byte == b')' { b'(' } else { byte - 2 };
                if !open.is_some_and(|at| self.bytes[at] == wanted) {
                    return self.wrong_bracket(lo, byte as char, open);
                }
            }
            _ => {}
        }
        self.token(kind, lo)
    }

    /// The end of what is between braces in an f-string, or the start of its format.
    fn end_of_field(&mut self, lo: usize, byte: u8) -> Option<Token> {
        let format = self.formats.last_mut()?;
        if self.open.len() != format.level || !matches!(byte, b':' | b'}') {
            return None;
        }
        if byte == b'}' {
            self.open.pop();
            format.level -= 1;
        }
        self.in_text = true;
        self.at = lo + 1;
        Some(self.token(if byte == b'}' { Kind::CloseBrace } else { Kind::Colon }, lo))
    }

    #[cold]
    fn wrong_bracket(&mut self, lo: usize, byte: char, open: Option<usize>) -> Token {
        let Some(at) = open else {
            return self.fail(format!("this `{byte}` was never opened"), lo, lo + 1, "");
        };
        let title = format!("`{byte}` doesn't close `{}`", self.bytes[at] as char);
        let problem = Diagnostic::new("E0101", title, self.span(lo, lo + 1), "closed here");
        self.stop(Box::new(problem.also(self.span(at, at + 1), "opened here")))
    }

    /// Everything that is rare: comments, joined lines, the end, and mistakes.
    #[inline(never)]
    fn other(&mut self, lo: usize, byte: u8) -> Option<Token> {
        match byte {
            b'#' => self.skip_comment(),
            b'\r' if self.peek(1) == b'\n' => self.at += 1,
            b'\\' => {
                let size = if self.peek(1) == b'\r' && self.peek(2) == b'\n' { 3 } else { 2 };
                if self.peek(size - 1) != b'\n' {
                    return Some(self.fail("unexpected character after a line continuation", lo, lo + 1, ""));
                }
                self.at += size;
            }
            b'.' if self.peek(1).is_ascii_digit() => return Some(self.number(lo)),
            b'.' => {
                let dots = self.peek(1) == b'.' && self.peek(2) == b'.';
                self.at += if dots { 3 } else { 1 };
                return Some(self.token(if dots { Kind::Ellipsis } else { Kind::Dot }, lo));
            }
            b'!' if self.peek(1) == b'=' => {
                self.at += 2;
                return Some(self.token(Kind::NotEq, lo));
            }
            b'!' if self.formats.last().is_some_and(|f| f.level == self.open.len()) => {
                self.at += 1;
                while self.peek(0).is_ascii_alphanumeric() {
                    self.at += 1;
                }
                if !matches!(&self.bytes[lo + 1..self.at], b"r" | b"s" | b"a") {
                    return Some(self.fail("only `!r`, `!s` and `!a` are allowed here", lo, self.at.max(lo + 1), ""));
                }
                return Some(self.token(Kind::Conversion, lo));
            }
            0 if lo >= self.end => return Some(self.finish()),
            _ => {
                let c = self.text[lo..].chars().next().unwrap_or(' ');
                let span = self.span(lo, lo + c.len_utf8());
                return Some(self.stop(Box::new(if c.is_alphabetic() && !c.is_ascii() {
                    Diagnostic::unsupported("names with letters outside ASCII are", span)
                } else {
                    Diagnostic::new("E0101", format!("`{}` isn't valid here", c.escape_debug()), span, "")
                })));
            }
        }
        None
    }

    #[inline]
    fn skip_comment(&mut self) {
        loop {
            let found = find(self.word_at(self.at), b'\n');
            if found != 0 {
                self.at += found.trailing_zeros() as usize / 8;
                return;
            }
            if self.at + 8 >= self.end {
                self.at = self.end;
                return;
            }
            self.at += 8;
        }
    }

    /// The end of the file closes the last line and every block. A mistake ends it too, and is only
    /// told once, so that everybody who reads on gets to the end.
    fn finish(&mut self) -> Token {
        self.at = self.end;
        if self.problem.is_none() {
            if let Some(format) = self.formats.last() {
                return self.fail(NEVER_CLOSED, format.quote_at, format.quote_at + 1, "starts here");
            }
            if let Some(&at) = self.open.last() {
                let problem = self.never_closed(at);
                return self.stop(problem);
            }
        }
        if !self.line_start {
            self.line_start = true;
            return self.token(Kind::Newline, self.at);
        }
        if self.indents.len() > 1 {
            self.indents.pop();
            return self.token(Kind::Dedent, self.at);
        }
        self.token(Kind::End, self.at)
    }

    /// Skips empty lines and compares the indentation of the next one with the last.
    #[inline]
    fn start_line(&mut self) -> Option<Token> {
        if self.dedents > 0 {
            self.dedents -= 1;
            return Some(self.token(Kind::Dedent, self.at));
        }
        loop {
            while let Some(left_out) = self.left_out.pop_if(|span| span.lo as usize == self.start + self.at) {
                self.at = left_out.hi as usize - self.start;
            }
            let lo = self.at;
            let mut width = 0;
            loop {
                let other = self.word_at(self.at) ^ (ONES * b' ' as u64);
                if other != 0 {
                    let spaces = other.trailing_zeros() as usize / 8;
                    self.at += spaces;
                    width += spaces;
                    break;
                }
                self.at += 8;
                width += 8;
            }
            let mut narrow = width;
            if matches!(self.peek(0), b'\t' | 0x0c) {
                (width, narrow) = self.measure_tabs(lo);
            }
            match self.peek(0) {
                b'\n' => self.at += 1,
                b'\r' if self.peek(1) == b'\n' => self.at += 2,
                b'#' => self.skip_comment(),
                0 if self.at >= self.end => return Some(self.finish()),
                _ => return self.indent(lo, width as u32, narrow as u32),
            }
        }
    }

    #[inline]
    fn indent(&mut self, lo: usize, width: u32, narrow: u32) -> Option<Token> {
        self.line_start = false;
        let current = *self.indents.last().expect("the first level is never removed");
        if (width, narrow) == current {
            return None;
        }
        if width.cmp(&current.0) != narrow.cmp(&current.1) {
            return Some(self.fail("this indentation mixes tabs and spaces", lo, self.at, "use one or the other"));
        }
        if width > current.0 {
            self.levels.truncate(self.indents.len());
            self.levels.push((width, narrow));
            self.indents.push((width, narrow));
            return Some(self.token(Kind::Indent, lo));
        }
        while width < self.indents.last().map_or(0, |i| i.0) {
            self.indents.pop();
            self.dedents += 1;
        }
        if Some(&(width, narrow)) != self.indents.last() {
            return Some(self.fail("this indentation doesn't match any earlier line", lo, self.at, ""));
        }
        self.dedents -= 1;
        Some(self.token(Kind::Dedent, self.at))
    }

    #[cold]
    fn measure_tabs(&mut self, lo: usize) -> (usize, usize) {
        self.at = lo;
        let (mut width, mut narrow) = (0, 0);
        loop {
            match self.peek(0) {
                b' ' => (width, narrow) = (width + 1, narrow + 1),
                b'\t' => (width, narrow) = ((width / 8 + 1) * 8, narrow + 1),
                0x0c => (width, narrow) = (0, 0),
                _ => return (width, narrow),
            }
            self.at += 1;
        }
    }

    #[inline]
    fn number(&mut self, lo: usize) -> Token {
        while self.peek(0).is_ascii_digit() {
            self.at += 1;
        }
        let next = self.peek(0);
        // Almost every number is plain digits that don't start with 0.
        if next != b'.'
            && !next.is_ascii_alphanumeric()
            && next != b'_'
            && (self.bytes[lo] != b'0' || self.at == lo + 1)
        {
            return self.token(Kind::Int, lo);
        }
        self.at = lo;
        self.long_number(lo)
    }

    /// Skips digits with single underscores between them, and says if there were any.
    fn digits(&mut self, valid: fn(&u8) -> bool) -> bool {
        let from = self.at;
        loop {
            let skip = (self.peek(0) == b'_' && self.at > from) as usize;
            if !valid(&self.peek(skip)) {
                return self.at > from;
            }
            self.at += skip + 1;
        }
    }

    #[inline(never)]
    fn long_number(&mut self, lo: usize) -> Token {
        let based: Option<fn(&u8) -> bool> = match (self.peek(0), self.peek(1) | 32) {
            (b'0', b'x') => Some(u8::is_ascii_hexdigit),
            (b'0', b'o') => Some(|b| matches!(b, b'0'..=b'7')),
            (b'0', b'b') => Some(|b| matches!(b, b'0' | b'1')),
            _ => None,
        };
        let (mut kind, mut valid) = (Kind::Int, true);
        if let Some(digit) = based {
            self.at += 2;
            // `0x_ff` is allowed.
            self.at += (self.peek(0) == b'_') as usize;
            valid = self.digits(digit);
        } else {
            self.digits(u8::is_ascii_digit);
            if self.peek(0) == b'.' {
                self.at += 1;
                self.digits(u8::is_ascii_digit);
                kind = Kind::Float;
            }
            let sign = matches!(self.peek(1), b'+' | b'-') as usize;
            if self.peek(0) | 32 == b'e' && self.peek(1 + sign).is_ascii_digit() {
                self.at += 1 + sign;
                self.digits(u8::is_ascii_digit);
                kind = Kind::Float;
            }
            if self.peek(0) | 32 == b'j' {
                self.at += 1;
                kind = Kind::Float;
            }
            let digits = &self.bytes[lo..self.at];
            if kind == Kind::Int && digits[0] == b'0' && digits.iter().any(|b| !matches!(b, b'0' | b'_')) {
                let label = "write `0o` in front for an octal number";
                return self.fail("a number can't start with 0", lo, self.at, label);
            }
        }
        if !valid || self.peek(0).is_ascii_alphanumeric() || self.peek(0) == b'_' {
            while self.peek(0).is_ascii_alphanumeric() || self.peek(0) == b'_' {
                self.at += 1;
            }
            return self.fail("this isn't a valid number", lo, self.at, "");
        }
        self.token(kind, lo)
    }

    /// Whether a number is the imaginary part of a complex one, as in `3j`.
    pub fn is_imaginary(&self, token: Token) -> bool {
        self.text(token).ends_with(['j', 'J'])
    }

    /// The value of a whole number, or `None` when it needs more than 64 bits.
    #[inline]
    pub fn int_value(&self, token: Token) -> Option<u64> {
        let digits = self.text(token).as_bytes();
        // Up to 18 plain digits can't overflow.
        if digits.len() <= 18 && digits.iter().all(u8::is_ascii_digit) {
            return Some(digits.iter().fold(0, |value, b| value * 10 + (b - b'0') as u64));
        }
        let text: String = digits.iter().filter(|b| **b != b'_').map(|b| *b as char).collect();
        match text.get(..2).map(str::to_ascii_lowercase).as_deref() {
            Some("0x") => u64::from_str_radix(&text[2..], 16).ok(),
            Some("0o") => u64::from_str_radix(&text[2..], 8).ok(),
            Some("0b") => u64::from_str_radix(&text[2..], 2).ok(),
            _ => text.parse().ok(),
        }
    }

    pub fn float_value(&self, token: Token) -> f64 {
        let text = self.text(token).trim_end_matches(['j', 'J']);
        let text = if text.contains('_') { Cow::Owned(text.replace('_', "")) } else { Cow::Borrowed(text) };
        text.parse().expect("the lexer checked the digits")
    }

    #[cold]
    fn prefixed_string(&mut self, symbols: &mut Symbols<'a>, lo: usize) -> Token {
        let prefix = self.text[lo..self.at].to_ascii_lowercase();
        match prefix.as_str() {
            "r" | "u" => self.string(lo, self.at, prefix == "r"),
            "f" | "fr" | "rf" | "t" | "tr" | "rt" => {
                let (quote_at, outside) = (self.at, self.open.len());
                let quote = self.bytes[quote_at];
                let triple = self.bytes[quote_at + 1] == quote && self.bytes[quote_at + 2] == quote;
                self.at += if triple { 3 } else { 1 };
                self.formats.push(Format { quote_at, triple, raw: prefix.len() == 2, outside, level: outside });
                self.in_text = true;
                self.token(if prefix.contains('t') { Kind::Template } else { Kind::Format }, lo)
            }
            "b" | "br" | "rb" => {
                let found = self.string(lo, self.at, true);
                if found.kind != Kind::Str {
                    return found;
                }
                let found = Token { kind: Kind::Bytes, ..found };
                self.bytes_value(found).map_or_else(|problem| self.stop(problem), |_| found)
            }
            _ => {
                // A name right before a string is a mistake, but one for the parser.
                let name = &self.text[lo..self.at];
                let start = name.bytes().rev().fold(0, |word, b| word << 8 | b as u64);
                let sym = symbols.intern(name, start, mix(0, start));
                let kind = KEYWORDS.get(sym.0 as usize).map_or(Kind::Name, |k| k.1);
                Token { sym, ..self.token(kind, lo) }
            }
        }
    }

    /// Finds the end of a string whose opening quote is at `quote_at`.
    fn string(&mut self, lo: usize, quote_at: usize, raw: bool) -> Token {
        let quote = self.bytes[quote_at];
        let triple = self.bytes[quote_at + 1] == quote && self.bytes[quote_at + 2] == quote;
        let size = if triple { 3 } else { 1 };
        self.at = quote_at + size;
        loop {
            let word = self.word_at(self.at);
            let mut found = find(word, quote) | find(word, b'\\') | find(word, 0);
            if !triple {
                found |= find(word, b'\n');
            }
            if found == 0 {
                self.at += 8;
                continue;
            }
            self.at += found.trailing_zeros() as usize / 8;
            match self.peek(0) {
                byte if byte == quote && (!triple || self.peek(1) == quote && self.peek(2) == quote) => {
                    self.at += size;
                    break;
                }
                b'\\' if self.at + 1 < self.end => self.at += 2,
                b'\n' if !triple => {
                    return self.fail(NEVER_CLOSED, quote_at, quote_at + size, "starts here");
                }
                _ if self.at >= self.end => {
                    return self.fail(NEVER_CLOSED, quote_at, quote_at + size, "starts here");
                }
                _ => self.at += 1,
            }
        }
        let token = self.token(Kind::Str, lo);
        // Escapes are checked here, so that mistakes are found in the order of the text.
        if !raw && let Err(problem) = self.text_value(token) {
            return self.stop(problem);
        }
        token
    }

    /// The next token of an f-string outside of its braces: text, `{`, or the end.
    #[cold]
    fn piece(&mut self) -> Token {
        let Some(format) = self.formats.last_mut() else { return self.finish() };
        let (lo, quote, size) = (self.at, self.bytes[format.quote_at], if format.triple { 3 } else { 1 });
        let is_spec = format.level > format.outside;
        loop {
            let (byte, next) = (self.bytes[self.at], self.bytes[self.at + 1]);
            let is_end = byte == quote && (!format.triple || next == quote && self.bytes[self.at + 2] == quote);
            match byte {
                0 if self.at >= self.end => {
                    let at = format.quote_at;
                    return self.fail(NEVER_CLOSED, at, at + size, "starts here");
                }
                b'\n' if !format.triple => {
                    let at = format.quote_at;
                    return self.fail(NEVER_CLOSED, at, at + size, "starts here");
                }
                b'{' | b'}' if !is_spec && next == byte => self.at += 2,
                b'}' if !is_spec => {
                    let at = self.at;
                    return self.fail("this `}` was never opened", at, at + 1, "write `}}` for a `}` in the text");
                }
                b'{' | b'}' => break,
                _ if is_end => break,
                b'\\' if !format.raw && next == b'N' => {
                    let span = self.span(self.at, self.at + 2);
                    return self.stop(Box::new(Diagnostic::unsupported("names of characters are", span)));
                }
                // A brace after it still has its meaning.
                b'\\' if !matches!(next, b'{' | b'}') => self.at += 2,
                _ => self.at += 1,
            }
        }
        if self.at > lo {
            let token = Token { sym: Sym(format.raw as u32 | (is_spec as u32) << 1), ..self.token(Kind::Piece, lo) };
            return match self.piece_value(token) {
                Err(problem) => self.stop(problem),
                Ok(_) => token,
            };
        }
        self.in_text = false;
        match self.bytes[lo] {
            b'{' => {
                self.open.push(lo);
                format.level += 1;
                self.at += 1;
                self.token(Kind::OpenBrace, lo)
            }
            b'}' => {
                self.at += 1;
                self.open.pop();
                format.level -= 1;
                self.in_text = true;
                self.token(Kind::CloseBrace, lo)
            }
            _ if is_spec => {
                let at = self.open.last().map_or(lo, |&at| at);
                self.fail("this `{` is never closed", at, at + 1, "opened here")
            }
            _ => {
                self.at += size;
                self.formats.pop();
                self.token(Kind::FormatEnd, lo)
            }
        }
    }

    /// The text that a piece of an f-string stands for.
    pub fn piece_value(&self, token: Token) -> Result<Cow<'a, str>> {
        let text = self.unescape(self.text(token), token.sym.0 & 1 != 0, token.hi)?;
        let is_spec = token.sym.0 & 2 != 0;
        if is_spec || !text.contains(['{', '}']) {
            return Ok(text);
        }
        Ok(Cow::Owned(text.replace("{{", "{").replace("}}", "}")))
    }

    /// The text that a string stands for. Without escapes, that is the source itself.
    pub fn text_value(&self, token: Token) -> Result<Cow<'a, str>> {
        let (body, prefix, end) = self.between_quotes(token);
        self.unescape(body, prefix.eq_ignore_ascii_case("r"), end)
    }

    /// The bytes that `b"..."` stands for, each as the character with that number.
    pub fn bytes_value(&self, token: Token) -> Result<Cow<'a, str>> {
        let (body, prefix, end) = self.between_quotes(token);
        if let Some((at, letter)) = body.char_indices().find(|(_, letter)| !letter.is_ascii()) {
            let lo = end - (body.len() - at) as u32;
            let title = "bytes can only be written with ASCII characters";
            let problem = Diagnostic::new("E0101", title, Span::new(lo, lo + letter.len_utf8() as u32), "");
            return Err(Box::new(problem.help("`\"...\".encode()` gives the bytes of any text")));
        }
        let value = self.unescape(body, prefix.contains(['r', 'R']), end)?;
        match value.chars().find(|&letter| letter > '\u{ff}') {
            Some(_) => {
                let span = Span::new(token.lo, token.hi);
                let title = "bytes have numbers below 256";
                let label = "`\\u`, `\\U` and large octal numbers are only for text";
                Err(Box::new(Diagnostic::new("E0101", title, span, label)))
            }
            None => Ok(value),
        }
    }

    /// What is in a string, what comes before its quotes, and where the end of the first is.
    fn between_quotes(&self, token: Token) -> (&'a str, &'a str, u32) {
        let text = self.text(token);
        let quoted = text.trim_start_matches(|c| c != '"' && c != '\'');
        let quote = &quoted[..1];
        let size = if quoted.len() >= 6 && quoted.starts_with(&quote.repeat(3)) { 3 } else { 1 };
        (&quoted[size..quoted.len() - size], &text[..text.len() - quoted.len()], token.hi - size as u32)
    }

    /// Replaces the escapes in a piece of the source that ends at `end`.
    fn unescape(&self, body: &'a str, raw: bool, end: u32) -> Result<Cow<'a, str>> {
        if !body.contains(['\\', '\r']) {
            return Ok(Cow::Borrowed(body));
        }
        let mut value = String::with_capacity(body.len());
        let mut rest = body.chars();
        while let Some(c) = rest.next() {
            match c {
                '\\' if raw => {
                    value.push('\\');
                    value.extend(rest.next());
                }
                '\\' => {
                    let at = end - rest.as_str().len() as u32 - 1;
                    self.escape(&mut rest, &mut value, at)?;
                }
                // Python reads every line ending as `\n`.
                '\r' if rest.as_str().starts_with('\n') => {}
                _ => value.push(c),
            }
        }
        Ok(Cow::Owned(value))
    }

    fn escape(&self, rest: &mut std::str::Chars, value: &mut String, at: u32) -> Result<()> {
        let c = rest.next().unwrap_or(' ');
        fn code(rest: &mut std::str::Chars, size: usize) -> Option<char> {
            let digits = rest.as_str().get(..size).filter(|d| d.bytes().all(|b| b.is_ascii_hexdigit()))?;
            let code = u32::from_str_radix(digits, 16).ok().and_then(char::from_u32)?;
            rest.nth(size - 1);
            Some(code)
        }
        let known = match c {
            '\n' => return Ok(()),
            '\r' if rest.as_str().starts_with('\n') => {
                rest.next();
                return Ok(());
            }
            '\\' | '\'' | '"' => Some(c),
            'n' => Some('\n'),
            't' => Some('\t'),
            'r' => Some('\r'),
            'a' => Some('\x07'),
            'b' => Some('\x08'),
            'f' => Some('\x0c'),
            'v' => Some('\x0b'),
            '0'..='7' => {
                let mut code = c as u32 - '0' as u32;
                for _ in 0..2 {
                    if let Some(digit) = rest.as_str().chars().next().and_then(|d| d.to_digit(8)) {
                        code = code * 8 + digit;
                        rest.next();
                    }
                }
                char::from_u32(code)
            }
            'x' => code(rest, 2),
            'u' => code(rest, 4),
            'U' => code(rest, 8),
            _ => None,
        };
        let Some(known) = known else {
            let span = Span::new(at, at + 1 + c.len_utf8() as u32);
            let half = rest.as_str().get(..4).filter(|_| c == 'u').and_then(|code| u32::from_str_radix(code, 16).ok());
            if half.is_some_and(|code| (0xD800..0xE000).contains(&code)) {
                return Err(Box::new(Diagnostic::unsupported("text with only half of a character is", span)));
            }
            let title = format!("`\\{}` isn't a valid escape", c.escape_debug());
            return Err(Box::new(Diagnostic::new("E0101", title, span, "write `\\\\` for a backslash")));
        };
        value.push(known);
        Ok(())
    }

    /// A comment in the first two lines can name an encoding, like `# coding: latin-1`.
    /// Python would read the text differently then, so only UTF-8 is accepted.
    fn check_encoding(&self) -> Result<()> {
        let mut start = 0;
        for line in self.text[..self.end].split_inclusive('\n').take(2) {
            let code = line.trim_start_matches([' ', '\t', '\x0c', '\u{feff}']);
            if let Some(comment) = code.strip_prefix('#')
                && let Some(at) = comment.find("coding")
                && let Some(rest) = comment[at + 6..].strip_prefix([':', '='])
            {
                let name = rest.trim_start_matches([' ', '\t']);
                let name = name.split(|c: char| !c.is_ascii_alphanumeric() && !"-_.".contains(c)).next().unwrap_or("");
                let known = name.to_ascii_lowercase().replace('_', "-");
                if self.text.starts_with('\u{feff}') && !known.starts_with("utf-8") {
                    let span = self.span(start, start + line.trim_end().len());
                    let title = "after a byte order mark, the encoding must be written `utf-8`";
                    return Err(Box::new(Diagnostic::new("E0101", title, span, "")));
                }
                if !name.is_empty() && !matches!(known.as_str(), "utf-8" | "utf8" | "ascii" | "us-ascii") {
                    let span = self.span(start, start + line.trim_end().len());
                    return Err(Box::new(Diagnostic::unsupported(&format!("the encoding `{name}` is"), span)));
                }
            }
            if !code.trim().is_empty() && !code.starts_with('#') {
                break;
            }
            start += line.len();
        }
        Ok(())
    }
}

/// A mask for the first `count` bytes of a word, for counts below 8.
#[inline]
const fn keep(count: usize) -> u64 {
    (1 << (count * 8)) - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_recognised_eight_at_a_time() {
        for byte in 0..=255u8 {
            let is_name = byte.is_ascii_alphanumeric() || byte == b'_';
            for place in 0..8 {
                let mut word = *b"aZ_09mA_";
                word[place] = byte;
                let marks = outside_names(u64::from_le_bytes(word));
                assert_eq!(marks, if is_name { 0 } else { 0x80 << (place * 8) }, "{byte} at {place}");
            }
        }
    }
}
