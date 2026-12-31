//! What a file of the library consists of, and which words each part of it needs. The build script
//! looks at all files once, so that nobody has to when a program is compiled. Only the functions for
//! the formats of `struct` are made for one program.

use std::ops::Range;

/// A definition in a file of the library, or an import.
pub struct Part<'a> {
    /// All that can be meant.
    pub names: Vec<&'a str>,
    /// Where it is in the text.
    pub place: Range<usize>,
    /// The class around a method that a program can do without, or before `date.min = ...`.
    pub class: Option<usize>,
    /// What an import is from.
    pub module: Option<&'a str>,
    /// Whether this import is only there for programs with one of its names.
    pub is_if_named: bool,
}

/// What the compiler knows about a part of the library. All names are numbers, and all places count from
/// the start of the library.
#[derive(Clone, Copy, Debug, Default)]
pub struct Row {
    pub lo: u32,
    pub hi: u32,
    pub class: Option<u16>,
    /// The file that this is in, and the one that it imports.
    pub file: u8,
    pub module: Option<u8>,
    pub is_if_named: bool,
    pub is_class: bool,
    /// Whether this is the class of other parts, and where those start that are inside of it, and how many.
    pub has_members: bool,
    pub methods: (u16, u16),
    /// Whether this is one of [`OF_ERRORS`].
    pub is_of_errors: bool,
    /// Whether it is only for programs with a `memoryview`.
    pub takes_view: bool,
    /// Whether it makes bytes, or says that a function of the runtime does.
    pub makes_bytes: bool,
    /// Whether it has an `Any` in a type.
    pub takes_any: bool,
    /// Where its names and what it needs start in their tables, and how many there are.
    pub names: (u16, u8),
    pub needs: (u32, u16),
}

/// The numbers of files that are special: that with `bytes`, and the last one that everybody knows.
pub const BYTES: u8 = 4;
pub const ENUMS: u8 = 8;

/// The zero bytes after each text, which the lexer needs.
pub const PADDING: usize = 16;

/// What a part needs is the number of another one, or that of a name and this.
pub const IS_NAME: usize = 1 << 15;

/// What every exception has and few programs look at, with what that needs.
pub const OF_ERRORS: [&str; 26] = [
    "__cause__",
    "__context__",
    "__suppress_context__",
    "__notes__",
    "add_note",
    "_notes",
    "__traceback__",
    "with_traceback",
    "_calls",
    "_count",
    "_arguments",
    "_shows_later",
    "_make_texts",
    "_take_parts",
    "_values_in",
    "_value_at",
    "ErrorPlaces",
    "ErrorPlace",
    "ErrorPasses",
    "ErrorForgets",
    "ErrorNear",
    "ErrorTrace",
    "_code",
    "_frame",
    "_traceback",
    "_calls_at",
];

/// Those of them whose calls are left out too.
const RARE_LINES: [&str; 2] = ["_make_texts", "_take_parts"];

/// After an import of names that a file of the library has from another one, which has nothing for
/// programs without any of these names.
const IF_NAMED: &str = "  # if named";

/// Every word in a text that could be a name.
pub fn words(text: &str) -> impl Iterator<Item = &str> {
    let is_part = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_';
    let mut rest = text.as_bytes();
    std::iter::from_fn(move || {
        let start = rest.iter().position(is_part)?;
        let word = &rest[start..];
        let size = word.iter().position(|b| !is_part(b)).unwrap_or(word.len());
        rest = &word[size..];
        // It is all ASCII.
        Some(std::str::from_utf8(&word[..size]).unwrap_or_default())
    })
}

/// A number for a word that others hardly have.
pub fn mixed(word: &str) -> u64 {
    let bytes = word.as_bytes();
    let short = || bytes.iter().fold(0, |all, &byte| all << 8 | u64::from(byte));
    let first = bytes.first_chunk().map_or_else(short, |bytes| u64::from_le_bytes(*bytes));
    let last = bytes.last_chunk().map_or(0, |bytes| u64::from_le_bytes(*bytes));
    let all = (first ^ last.rotate_left(29) ^ bytes.len() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    all ^ all >> 32
}

/// The name of a function in `bytes.py` says which method of which type it is.
pub fn method(name: &str) -> Option<(&str, &str)> {
    let (of, method) = name.strip_prefix('_')?.split_once('_')?;
    // `new` is for `bytes(...)` itself.
    matches!(of, "bytes" | "bytearray" | "str" | "int" | "float" | "new").then_some((of, method))
}

/// The names after `# kind:` in the first lines of a file.
pub fn listed<'a>(text: &'a str, kind: &str) -> impl Iterator<Item = &'a str> {
    let lines = text.lines().take_while(|line| line.starts_with("# "));
    lines.filter_map(move |line| line[2..].strip_prefix(kind)?.strip_prefix(": ")).flat_map(|names| names.split(' '))
}

/// What the files of the library call the systems that have something this one doesn't.
pub fn other_systems(system: &str) -> &'static [&'static str] {
    match system {
        "macos" => &["Linux", "Windows"],
        "windows" => &["macOS", "Linux", "Unix"],
        _ => &["macOS", "Windows"],
    }
}

/// Where a word of the library stands.
pub enum Named<'t> {
    ForCompiler,
    Alone,
    /// After the dot of this, which is empty if it isn't a name.
    After(&'t str),
}

/// Where a line has texts that are only data. Those after what a type can follow may be names, and a
/// line where a text has code in it, or where one starts or ends that has several lines, has none.
fn texts(line: &str) -> Vec<Range<usize>> {
    let (bytes, mut all, mut at) = (line.as_bytes(), vec![], 0);
    while let Some(start) = (at..bytes.len()).find(|&at| matches!(bytes[at], b'"' | b'\'' | b'#')) {
        let mut prefix = bytes[..start].iter().rev().take_while(|b| b.is_ascii_alphabetic());
        if bytes[start] == b'#' {
            break;
        }
        if bytes[start..].starts_with(b"\"\"\"") || prefix.any(|b| matches!(b, b'f' | b'F' | b't' | b'T')) {
            return vec![];
        }
        let mut end = start + 1;
        while end < bytes.len() && bytes[end] != bytes[start] {
            end += 1 + usize::from(bytes[end] == b'\\');
        }
        if !line[..start].trim_end().ends_with([':', '>', '|', '[']) {
            all.push(start..end);
        }
        at = end + 1;
    }
    all
}

/// What a part of the library needs by its words, each one with what is before its dot, if there is one.
/// A line with only a comment counts for its names that start with `_`, because some are for the compiler,
/// which nothing else says.
pub fn needs(text: &str) -> impl Iterator<Item = (&str, Named<'_>)> {
    text.lines().flat_map(|line| {
        let is_comment = line.trim_start().starts_with('#');
        let place = move |word: &str| word.as_ptr() as usize - line.as_ptr() as usize;
        let texts = if is_comment { vec![] } else { texts(line) };
        let named = move |word: &str| {
            let before = &line[..place(word)];
            let is_part = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.');
            match before.strip_suffix('.') {
                _ if is_comment => Named::ForCompiler,
                None => Named::Alone,
                Some(path) => Named::After(&path[path.trim_end_matches(is_part).len()..]),
            }
        };
        let is_name = move |word: &&str| match is_comment {
            true => word.starts_with('_'),
            false => !texts.iter().any(|text| text.contains(&place(word))),
        };
        words(line).filter(is_name).map(move |word| (word, named(word)))
    })
}

/// Whether a part of the library makes bytes, or says that a function of the runtime does.
pub fn makes_bytes(text: &str) -> bool {
    ["bytes(", "bytearray(", "b\"", "-> bytes", "-> bytearray", "[bytes"].iter().any(|made| text.contains(made))
}

/// Everything on the first level of a file, and after that the methods that a program can do without.
pub fn parts<'a>(text: &'a str, file: &str) -> Vec<Part<'a>> {
    let is_no_name = |c: char| !c.is_ascii_alphanumeric() && !matches!(c, '_' | ',' | ' ');
    let (mut all, mut at, mut is_decorated): (Vec<Part>, _, _) = (vec![], 0, false);
    for line in text.split_inclusive('\n') {
        let lo = at;
        at += line.len();
        let begins = line.as_bytes()[0];
        if !begins.is_ascii_alphabetic() && !matches!(begins, b'_' | b'@') {
            continue;
        }
        if !std::mem::replace(&mut is_decorated, begins == b'@') {
            all.push(Part { names: vec![], place: lo..lo, class: None, module: None, is_if_named: false });
        }
        let Some((part, before)) = all.split_last_mut() else { unreachable!("one was just added") };
        let line = line.trim_end();
        part.is_if_named = line.ends_with(IF_NAMED);
        let line = line.strip_suffix(IF_NAMED).unwrap_or(line);
        part.names = match line.split_once("import ") {
            Some((from, names)) if from.is_empty() || from.starts_with("from ") => {
                part.module = Some(from.strip_prefix("from ").unwrap_or(names).trim());
                names.split(',').filter_map(|name| words(name).last()).collect()
            }
            // `date.min = ...` is there for programs with a `min`.
            _ => match line.split_once(" = ") {
                Some((target, _)) if !target.contains(' ') => {
                    let class = target.split_once('.').map(|(class, _)| class);
                    part.class = class.and_then(|class| before.iter().rposition(|part| part.names == [class]));
                    // `table["x"].size = ...` goes with the table.
                    let mut words = words(target);
                    (if part.class.is_some() { words.last() } else { words.next() }).into_iter().collect()
                }
                // `FIRST, SECOND = 1, 2` is there for programs with any of them.
                Some((target, _)) if target.contains(", ") && !target.contains(is_no_name) => words(target).collect(),
                _ => {
                    let line = line.strip_prefix("type ").unwrap_or(line);
                    words(line).find(|word| !matches!(*word, "async" | "def" | "class")).into_iter().collect()
                }
            },
        };
        if part.names == ["_traceback"] {
            part.names.push("TracebackType");
        }
    }
    // Each one ends where the next one starts.
    let mut end = text.len();
    for part in all.iter_mut().rev() {
        part.place.end = std::mem::replace(&mut end, part.place.start);
    }
    for class in 0..all.len() {
        let is_class = |line: &str| line.starts_with("class ") && !line.contains("(Protocol");
        if text[all[class].place.clone()].lines().find(|line| !line.starts_with('@')).is_some_and(is_class) {
            methods(text, file, class, &mut all);
        }
    }
    all
}

/// The methods of a class that the program only needs if somebody mentions their names. That
/// isn't so for names that start with `_`, which are for Python or for the library itself. Only the
/// `__del__` of a collection is just for programs that have one too, and can see in which order
/// objects go away, a `__complex__` for those with complex numbers, and the attributes of exceptions
/// for those that look at them.
fn methods<'a>(text: &'a str, file: &str, class: usize, all: &mut Vec<Part<'a>>) {
    let whole = all[class].place.clone();
    let add = |all: &mut Vec<Part<'a>>, name: &'a str, place: Range<usize>| {
        all.push(Part { names: vec![name], place, class: Some(class), module: None, is_if_named: false });
    };
    // Files write what is left when they go away.
    let is_rare = |name: &str| match name {
        "__del__" => file == "collections",
        name => name == "__complex__" || OF_ERRORS.contains(&name),
    };
    let (mut at, mut start, mut open) = (whole.start, None, None);
    for line in text[whole.clone()].split_inclusive('\n') {
        let lo = at;
        at += line.len();
        let call = line.trim_start().strip_prefix("self.").and_then(|rest| rest.split('(').next());
        if let Some(call) = call.filter(|name| RARE_LINES.contains(name)) {
            if let Some(name) = open {
                add(all, name, start.replace(at).unwrap_or(lo)..lo);
            }
            add(all, call, lo..at);
        }
        // Everything else goes on with what is above it.
        let Some(member) = line.strip_prefix("    ").filter(|rest| !rest.starts_with([' ', ')', ']', '\n'])) else {
            continue;
        };
        if let Some(name) = open.take() {
            add(all, name, start.take().unwrap_or(lo)..lo);
        }
        if member.starts_with('@') {
            start.get_or_insert(lo);
        } else {
            let member = member.strip_prefix("async ").unwrap_or(member);
            let name = member.strip_prefix("def ").and_then(|rest| words(rest).next());
            let name = name.or(member.split_once(": ").map(|(name, _)| name).filter(|name| is_rare(name)));
            // Many programs have some `args`, few mean those of an exception, and fewer set them.
            let is_setter = || text[start.unwrap_or(lo)..lo].contains(".setter");
            let name = name.map(|name| match name {
                "args" if file == "builtins" && is_setter() => "_make_texts",
                "args" if matches!(file, "builtins" | "builtins.functions") => "_arguments",
                _ => name,
            });
            open = name.filter(|name| !name.starts_with('_') || is_rare(name));
            start = open.and(start.or(Some(lo)));
        }
    }
    if let (Some(name), Some(start)) = (open, start) {
        add(all, name, start..whole.end);
    }
}
