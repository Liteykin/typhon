//! The formats of `struct`: `struct.unpack(">2I", data)`.
//!
//! A format says which values there are, so its functions have types of their own: this one
//! returns a `tuple[int, int]`. For every format that is known before the program runs, the
//! library gets functions that only do what this format needs. They are written in Python like
//! the rest of the library, and use the parts in `library/struct.py`.

use crate::texts::{Code, DEEPEST, Found, Reader};
use crate::token::Kind;
use std::fmt::Write;
use typhon_base::{Packed, PackedProblem, Source};

/// The functions that have a format as their first argument. The last one is a class.
pub const PACKERS: [&str; 7] = ["pack", "pack_into", "unpack", "unpack_from", "iter_unpack", "calcsize", "Struct"];

/// Up to so many values have a type each. More of them are a `tuple[int, ...]`, which needs them
/// to be all of the same kind.
const MOST_VALUES: usize = 64;

const TOO_LONG: &str = "total struct size too long";

/// What to do about a format that only the running program knows.
pub const WRITE_IT: &str = "write the format as a text here, or in a variable that is set only once";

/// The functions for all formats, for [`Source::add_packed`].
#[derive(Default)]
pub struct PackedFormats {
    pub text: String,
    pub calls: Vec<Packed>,
}

/// Finds the formats in all files of the program. `None` if there is no call that needs one.
pub fn packed(source: &Source) -> Option<PackedFormats> {
    let mut found = PackedFormats::default();
    let mut known: Vec<String> = vec![];
    let files = (0..source.files().len()).filter(|&file| !Source::is_library(file));
    let readers = files.filter(|&file| Some(file) == source.examples() || source.text_of(file).contains("struct"));
    let readers: Vec<(usize, Reader)> = readers.filter_map(|file| Some((file, Reader::new(source, file)?))).collect();
    // Only then there have to be functions that take any number of values.
    let spreads = readers.iter().any(|(_, reader)| has_spread_values(reader));
    for (file, reader) in &readers {
        let mut names = reader.names("struct", &PACKERS);
        // The examples of a file know what is in it.
        if Some(*file) == source.examples()
            && let Some((_, main)) = readers.iter().find(|(file, _)| *file == Source::MAIN)
        {
            names.add(main.names("struct", &PACKERS));
        }
        for (at, which) in reader.calls(&names) {
            let arguments = reader.arguments(reader.open(at));
            let Some(first) = arguments.first() else { continue };
            let has_name = reader.kind(first.start + 1) == Some(Kind::Assign);
            let first = first.start + if has_name { 2 } else { 0 }..first.end;
            let mut call = Packed {
                call: reader.words[at].lo,
                function: PACKERS[which],
                name: String::new(),
                values: None,
                format: reader.span(&first),
                problem: None,
            };
            let is_bytes = reader.kind(first.start) == Some(Kind::Bytes);
            match reader.constant(first, DEEPEST) {
                Found::Code(Code { text, .. }) => match Format::read(&text) {
                    Ok(format) => {
                        let number = known.iter().position(|known| *known == text).unwrap_or_else(|| {
                            format.write(known.len(), spreads, &mut found.text);
                            known.push(text);
                            known.len() - 1
                        });
                        call.name = format!("_{}_{number}", PACKERS[which]);
                        call.values = PACKERS[which].starts_with("pack").then_some(format.count());
                    }
                    Err(problem) => call.problem = Some(problem),
                },
                _ if is_bytes => call.problem = Some(later("a format in `bytes` is", "write it as a text")),
                _ => call.problem = Some(later("a format that is only known while the program runs is", WRITE_IT)),
            }
            found.calls.push(call);
        }
    }
    (!found.calls.is_empty()).then_some(found)
}

fn later(what: &str, help: &'static str) -> PackedProblem {
    PackedProblem::Later { what: what.into(), help }
}

/// Whether something like `pack(format, *values)` is in a file.
fn has_spread_values(reader: &Reader) -> bool {
    (0..reader.words.len()).any(|at| {
        reader.kind(at + 1) == Some(Kind::OpenParen)
            && matches!(reader.text(at), "pack" | "pack_into")
            && reader.arguments(at + 1).iter().any(|argument| reader.kind(argument.start) == Some(Kind::Star))
    })
}

/// What there is for one value.
#[derive(Clone, Copy, PartialEq)]
enum Item {
    Number {
        letter: char,
        size: usize,
        is_signed: bool,
    },
    Real {
        size: usize,
    },
    Truth,
    Char,
    Text {
        size: usize,
    },
    /// A text with its length in the first byte.
    Counted {
        size: usize,
    },
}

impl Item {
    /// What a letter stands for, how many bytes it needs, and the multiple of which its place is.
    /// `None` is for a byte without a value. With `is_native`, it is as the machine likes it.
    fn of(letter: char, count: usize, is_native: bool) -> Option<(Option<Item>, usize, usize)> {
        let number = |size: usize| {
            let item = Item::Number { letter, size, is_signed: letter.is_ascii_lowercase() };
            Some((Some(item), size, if is_native { size } else { 1 }))
        };
        let real = |size: usize| Some((Some(Item::Real { size }), size, if is_native { size } else { 1 }));
        match letter {
            'x' => Some((None, 1, 1)),
            'c' => Some((Some(Item::Char), 1, 1)),
            '?' => Some((Some(Item::Truth), 1, 1)),
            's' => Some((Some(Item::Text { size: count }), count, 1)),
            'p' => Some((Some(Item::Counted { size: count }), count, 1)),
            'b' | 'B' => number(1),
            'h' | 'H' => number(2),
            'i' | 'I' => number(4),
            // This is a `long` in C, which is smaller on Windows.
            'l' | 'L' => number(if is_native && !cfg!(windows) { 8 } else { 4 }),
            'q' | 'Q' => number(8),
            'n' | 'N' if is_native => number(8),
            'e' => real(2),
            'f' => real(4),
            'd' => real(8),
            _ => None,
        }
    }

    /// Its type when it comes out.
    fn result(self) -> &'static str {
        match self {
            Item::Number { .. } => "int",
            Item::Real { .. } => "float",
            Item::Truth => "bool",
            Item::Char | Item::Text { .. } | Item::Counted { .. } => "bytes",
        }
    }

    /// The type that it takes. Python asks anything whether it is true.
    fn param(self) -> &'static str {
        match self {
            Item::Truth => "T",
            Item::Text { .. } | Item::Counted { .. } => "bytes | bytearray",
            _ => self.result(),
        }
    }

    /// The expression that reads it from `data`.
    fn read(self, at: &str, is_little: bool) -> String {
        let is_little = is_little as i32;
        match self {
            Item::Number { size: 8, is_signed: false, .. } => format!("_read_large(data, {at}, {is_little})"),
            Item::Number { size, is_signed, .. } => {
                format!("StructRead(data, {at}, {size}, {}, {is_little})", is_signed as i32)
            }
            Item::Real { size } => format!("StructReadFloat(data, {at}, {size}, {is_little})"),
            Item::Truth => format!("StructRead(data, {at}, 1, 0, 1) != 0"),
            Item::Char => format!("bytes(data[{at}:{at} + 1])"),
            Item::Text { size } => format!("bytes(data[{at}:{at} + {size}])"),
            Item::Counted { size } => format!("_read_counted(data, {at}, {size})"),
        }
    }

    /// The statements that write `value` into `to`. If `clear` is set, the buffer wasn't cleared
    /// upfront, so an error clears that many remaining bytes from `at` before raising.
    fn write(self, at: &str, value: &str, is_little: bool, clear: Option<&str>, indent: &str, text: &mut String) {
        let is_little = is_little as i32;
        let left = clear.unwrap_or("0");
        match self {
            Item::Number { letter, size, is_signed } => {
                let bits = 8 * size as u32 - is_signed as u32;
                if bits == 64 {
                    let _ = writeln!(text, "{indent}if 0 <= {value} <= 9223372036854775807:");
                    let _ = writeln!(text, "{indent}    StructWrite(to, {at}, 8, {is_little}, {value})");
                    let _ = writeln!(text, "{indent}else:");
                    let _ = writeln!(
                        text,
                        "{indent}    _write_unsigned(to, {at}, {is_little}, \"{letter}\", {value}, {left})"
                    );
                    return;
                }
                let highest = u64::MAX >> (64 - bits);
                let lowest = if is_signed { -(highest as i128) - 1 } else { 0 };
                let _ = writeln!(text, "{indent}if not {lowest} <= {value} <= {highest}:");
                if let Some(left) = clear {
                    let _ = writeln!(text, "{indent}    _clear(to, {at}, {left})");
                }
                let _ = writeln!(text, "{indent}    _out_of_range(\"{letter}\", \"{lowest}\", \"{highest}\")");
                let _ = writeln!(text, "{indent}StructWrite(to, {at}, {size}, {is_little}, {value})");
            }
            Item::Real { size } => {
                let _ = writeln!(text, "{indent}_write_float(to, {at}, {size}, {is_little}, {value}, {left})");
            }
            Item::Truth => {
                let _ = writeln!(text, "{indent}StructWrite(to, {at}, 1, 1, 1 if {value} else 0)");
            }
            Item::Char => {
                let _ = writeln!(text, "{indent}_write_char(to, {at}, {value}, {left})");
            }
            Item::Text { size } => {
                let _ = writeln!(text, "{indent}_write_text(to, {at}, {size}, {value})");
            }
            Item::Counted { size } => {
                let _ = writeln!(text, "{indent}_write_counted(to, {at}, {size}, {value})");
            }
        }
    }
}

/// The same thing several times, one after the other.
struct Run {
    item: Item,
    /// Where the first one is.
    at: usize,
    count: usize,
    /// How far one is from the next.
    size: usize,
}

struct Format {
    runs: Vec<Run>,
    size: usize,
    is_little: bool,
}

impl Format {
    /// Reads a format like Python does, with its messages.
    fn read(text: &str) -> Result<Format, PackedProblem> {
        let mistake = |what: &str| PackedProblem::Mistake(what.into());
        if text.contains('\0') {
            return Err(mistake("embedded null character"));
        }
        if !text.is_ascii() {
            return Err(mistake("non-ASCII character in struct format"));
        }
        let mut letters = text.chars().peekable();
        let order = letters.next_if(|letter| "<>=!@".contains(*letter)).unwrap_or('@');
        let is_native = order == '@';
        let (mut runs, mut size) = (vec![], 0usize);
        while let Some(letter) = letters.next() {
            if letter.is_ascii_whitespace() || letter == '\x0b' {
                continue;
            }
            let (mut letter, mut count) = (letter, None);
            while let Some(digit) = letter.to_digit(10) {
                let more = count.unwrap_or(0usize).checked_mul(10).and_then(|count| count.checked_add(digit as usize));
                count = Some(more.ok_or_else(|| mistake(TOO_LONG))?);
                letter = letters.next().ok_or_else(|| mistake("repeat count given without format specifier"))?;
            }
            let count = count.unwrap_or(1);
            if letter == 'P' && is_native {
                return Err(later("`P` in a format is", "write `N`, which has the same size"));
            }
            if matches!(letter, 'F' | 'D') {
                let help = "write `2f` or `2d`, for the two parts of the number";
                return Err(later(&format!("`{letter}` in a format is"), help));
            }
            let Some((item, each, multiple)) = Item::of(letter, count, is_native) else {
                return Err(mistake("bad char in struct format"));
            };
            let at = size.checked_next_multiple_of(multiple).ok_or_else(|| mistake(TOO_LONG))?;
            let count = if matches!(letter, 's' | 'p') { 1 } else { count };
            let end = each.checked_mul(count).and_then(|more| at.checked_add(more));
            size = end.filter(|&end| end <= i64::MAX as usize).ok_or_else(|| mistake(TOO_LONG))?;
            runs.extend(item.filter(|_| count > 0).map(|item| Run { item, at, count, size: each }));
        }
        let format = Format { runs, size, is_little: matches!(order, '<' | '=' | '@') };
        if format.is_long() && format.runs.len() > 1 {
            let what = format!("a format with more than {MOST_VALUES} values that aren't all of the same kind is");
            return Err(later(
                &what,
                "use a format for each part, with `unpack_from` or by adding the results of `pack`",
            ));
        }
        Ok(format)
    }

    /// How many values there are.
    fn count(&self) -> usize {
        self.runs.iter().fold(0, |sum, run| sum.saturating_add(run.count))
    }

    fn is_long(&self) -> bool {
        self.count() > MOST_VALUES
    }

    /// Whether every byte is overwritten by a fixed-width item that can only fail in its own check.
    /// Such formats skip clearing the whole region up front in `pack_into`, and clear the tail on
    /// error instead.
    fn is_dense(&self) -> bool {
        let mut at = 0;
        for run in &self.runs {
            if run.at != at || !matches!(run.item, Item::Number { .. } | Item::Real { .. } | Item::Char) {
                return false;
            }
            at += run.count * run.size;
        }
        self.size > 0 && at == self.size
    }

    /// The items of a format that isn't long, with their places.
    fn items(&self) -> Vec<(Item, usize)> {
        self.runs.iter().flat_map(|run| (0..run.count).map(|at| (run.item, run.at + at * run.size))).collect()
    }

    /// Writes everything that `struct` has for this format. The program only gets what it needs.
    fn write(&self, number: usize, spreads: bool, text: &mut String) {
        let (size, step) = (self.size, self.size.max(1));
        let ways = self.ways(spreads);
        let result = self.result();
        self.write_reading(number, &result, text);
        self.write_writing(number, text);
        let clear_upfront = if self.is_dense() { String::new() } else { format!("    _clear(buffer, at, {size})\n") };
        for Values { types, each, all, given } in &ways {
            let check = |function: &str| match all.is_empty() {
                true => String::new(),
                false => format!("    _check_count(\"{function}\", {}, len(values))\n", self.count()),
            };
            let _ = write!(
                text,
                "def _pack_{number}{types}(format: str{each}, /{all}) -> bytes:
{}    to = bytearray({size})
    _put_{number}(to, 0{given})
    return bytes(to)
def _pack_into_{number}{types}(format: str, buffer: bytearray, offset: int{each}, /{all}) -> None:
{}    at = _start(len(buffer), offset, {size}, True)
{clear_upfront}    _put_{number}(buffer, at{given})
",
                check("pack"),
                check("pack_into"),
            );
        }
        let bytes = "[B: (bytes, bytearray)]";
        let _ = write!(
            text,
            "def _unpack_{number}{bytes}(format: str, buffer: B, /) -> {result}:
    _check_size(len(buffer), {size})
    return _items_{number}(buffer, 0)
def _unpack_from_{number}{bytes}(format: str, /, buffer: B, offset: int = 0) -> {result}:
    return _items_{number}(buffer, _start(len(buffer), offset, {size}, False))
def _rows_{number}{bytes}(buffer: B) -> Iterator[{result}]:
    for at in range(0, len(buffer), {step}):
        yield _items_{number}(buffer, at)
def _iter_unpack_{number}{bytes}(format: str, buffer: B, /) -> Iterator[{result}]:
    _check_rows(len(buffer), {size})
    return _rows_{number}(buffer)
def _calcsize_{number}(format: str, /) -> int:
    return {size}
class _Struct_{number}(Struct):
    __module__ = \"_struct\"
    def __init__(self, format: str) -> None:
        self._format = format
        self._size = {size}
    def unpack{bytes}(self, buffer: B, /) -> {result}:
        return _unpack_{number}(self._format, buffer)
    def unpack_from{bytes}(self, /, buffer: B, offset: int = 0) -> {result}:
        return _unpack_from_{number}(self._format, buffer, offset)
    def iter_unpack{bytes}(self, buffer: B, /) -> Iterator[{result}]:
        return _iter_unpack_{number}(self._format, buffer)
"
        );
        for Values { types, each, all, given } in &ways {
            let given = if all.is_empty() { given } else { ", *values" };
            let _ = write!(
                text,
                "    def pack{types}(self{each}, /{all}) -> bytes:
        return _pack_{number}(self._format{given})
"
            );
        }
        for Values { types, each, all, given } in &ways {
            let given = if all.is_empty() { given } else { ", *values" };
            let _ = write!(
                text,
                "    def pack_into{types}(self, buffer: bytearray, offset: int{each}, /{all}) -> None:
        _pack_into_{number}(self._format, buffer, offset{given})
"
            );
        }
    }

    /// The type of all values together.
    fn result(&self) -> String {
        match &self.runs[..] {
            [] => "tuple[()]".into(),
            [run, ..] if self.is_long() => format!("tuple[{}, ...]", run.item.result()),
            _ => {
                let all: Vec<&str> = self.items().iter().map(|(item, _)| item.result()).collect();
                format!("tuple[{}]", all.join(", "))
            }
        }
    }

    /// How a call can give the values: each by itself, and `*values` if they have the same type.
    fn ways(&self, spreads: bool) -> Vec<Values> {
        let mut ways = vec![];
        if !self.is_long() {
            ways.push(Values::each(&self.items()));
        }
        if let [first, others @ ..] = &self.runs[..]
            && (self.is_long() || spreads)
            && others.iter().all(|run| run.item.param() == first.item.param())
        {
            ways.push(Values::together(first.item, self.count(), self.is_long()));
        }
        ways
    }

    /// The function that reads all values from a place on.
    fn write_reading(&self, number: usize, result: &str, text: &mut String) {
        let _ = writeln!(text, "def _items_{number}[B: (bytes, bytearray)](data: B, at: int) -> {result}:");
        if let ([run], true) = (&self.runs[..], self.is_long()) {
            let (start, end) = (run.at, run.at + run.count * run.size);
            let value = run.item.read("place", self.is_little);
            let places = format!("range(at + {start}, at + {end}, {})", run.size);
            let _ = writeln!(text, "    return tuple([{value} for place in {places}])");
            return;
        }
        let read = |(item, at): (Item, usize)| item.read(&format!("at + {at}"), self.is_little) + ",";
        let values: Vec<String> = self.items().into_iter().map(read).collect();
        let _ = writeln!(text, "    return ({})", values.join(" "));
    }

    /// The function that writes them.
    fn write_writing(&self, number: usize, text: &mut String) {
        let dense = self.is_dense();
        if let ([run], true) = (&self.runs[..], self.is_long()) {
            let kind = run.item.param();
            let types = if kind == "T" { "[T]" } else { "" };
            let _ =
                writeln!(text, "def _put_{number}{types}(to: bytearray, at: int, values: tuple[{kind}, ...]) -> None:");
            let _ = writeln!(text, "    place = at + {}\n    for value in values:", run.at);
            let clear = dense.then(|| format!("at + {} - place", self.size));
            run.item.write("place", "value", self.is_little, clear.as_deref(), "        ", text);
            let _ = writeln!(text, "        place += {}", run.size);
            return;
        }
        let items = self.items();
        let Values { types, each, .. } = Values::each(&items);
        let _ = writeln!(text, "def _put_{number}{types}(to: bytearray, at: int{each}) -> None:");
        for (index, (item, at)) in items.iter().enumerate() {
            let clear = dense.then(|| (self.size - *at).to_string());
            item.write(&format!("at + {at}"), &format!("v{index}"), self.is_little, clear.as_deref(), "    ", text);
        }
        if items.is_empty() {
            text.push_str("    pass\n");
        }
    }
}

/// The parts of a definition that say which values come, all but the first with a comma before.
struct Values {
    types: String,
    /// The parameters of values that come one by one, and the one that has all of them.
    each: String,
    all: String,
    /// How they go on to the function that writes them.
    given: String,
}

impl Values {
    fn each(items: &[(Item, usize)]) -> Values {
        let (mut types, mut each, mut given) = (vec![], String::new(), String::new());
        for (index, (item, _)) in items.iter().enumerate() {
            let mut kind = item.param().to_string();
            if *item == Item::Truth {
                kind = format!("T{index}");
                types.push(kind.clone());
            }
            let _ = write!(each, ", v{index}: {kind}");
            let _ = write!(given, ", v{index}");
        }
        let types = if types.is_empty() { String::new() } else { format!("[{}]", types.join(", ")) };
        Values { types, each, all: String::new(), given }
    }

    fn together(item: Item, count: usize, is_long: bool) -> Values {
        let types = if item == Item::Truth { "[T]" } else { "" }.to_string();
        let given = match is_long {
            true => ", values".to_string(),
            false => (0..count).map(|index| format!(", values[{index}]")).collect(),
        };
        Values { types, each: String::new(), all: format!(", *values: {}", item.param()), given }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(format: &str) -> usize {
        Format::read(format).unwrap_or_else(|_| panic!("{format} is right")).size
    }

    fn mistake(format: &str) -> String {
        match Format::read(format) {
            Err(PackedProblem::Mistake(text)) => text,
            _ => panic!("{format} is wrong"),
        }
    }

    #[test]
    fn sizes() {
        let native = [("bi", 8), ("ib", 5), ("b0i", 4), ("bhilqdnN", 48), ("x5s2p", 8), ("2e3f", 16), ("c?", 2)];
        let more = [("bxi", 8), ("bq", 16), ("?d", 16), ("3xh", 6), ("i0q", 8), ("", 0), ("0s3s", 3)];
        for (format, wanted) in native.into_iter().chain(more) {
            assert_eq!(size(format), wanted, "{format}");
            assert_eq!(size(&format!("@{format}")), wanted, "{format}");
        }
        assert_eq!(size("bl"), if cfg!(windows) { 8 } else { 16 });
        for (format, wanted) in [("<bhilqd", 27), (">2I", 8), ("!4sH 2x", 8), ("=bl", 5), ("<100s", 100)] {
            assert_eq!(size(format), wanted, "{format}");
        }
    }

    #[test]
    fn mistakes() {
        for format in ["2 i", " >i", "i<", "<n", "<P", "k", "5<"] {
            assert_eq!(mistake(format), "bad char in struct format");
        }
        assert_eq!(mistake("i2"), "repeat count given without format specifier");
        assert_eq!(mistake("99999999999999999999i"), TOO_LONG);
        assert_eq!(mistake("9223372036854775807h"), TOO_LONG);
    }

    #[test]
    fn values() {
        let result = |format: &str| Format::read(format).ok().map(|format| format.result());
        assert_eq!(result(">2I").as_deref(), Some("tuple[int, int]"));
        assert_eq!(result("<b?3s2x0i").as_deref(), Some("tuple[int, bool, bytes]"));
        assert_eq!(result(">1000d").as_deref(), Some("tuple[float, ...]"));
        assert_eq!(result("0i").as_deref(), Some("tuple[()]"));
        assert!(matches!(Format::read("70ib"), Err(PackedProblem::Later { .. })));
    }
}
