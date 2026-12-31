//! The library, of which a program only gets what it mentions.
//!
//! Most of it consists of functions that don't know each other. So before anything of it is
//! read, this looks at which of its names are in the text of the program, and in the parts of
//! the library that these need themselves. Everything else costs nothing.

use super::*;
use std::collections::HashMap;
use std::ops::Range;

/// A definition in a file of the library, or an import. Its names are all that can be meant.
struct Part<'a> {
    names: Vec<&'a str>,
    span: Span,
    file: usize,
    /// The class around a method that the program can do without, or before `date.min = ...`.
    class: Option<usize>,
    /// The file of the library that this imports.
    module: Option<usize>,
}

impl Part<'_> {
    /// Whether a word can mean this if it stands where only the names of these files are known. Those of
    /// the first files are known everywhere, and nobody can say of which class a method is.
    fn is_known(&self, files: Option<&[usize]>) -> bool {
        self.class.is_some() || self.file <= Source::ENUMS || files.is_none_or(|files| files.contains(&self.file))
    }
}

/// What the functions need that find attributes by their names.
const BY_NAME: &str = "_second _missing _missing_in_class _no_place _empty _no_setter _no_deleter _refused _is_among \
    _has_name _name_of _with_name _drop_name _no_key RefuseLater AttributeError KeyError";

/// What `vars(x)` and `x.__dict__` need.
const OF_OBJECT: &str = "_vars _with_place _with_extras _in_order _own_dict _own_get _own_pop _own_pop_or _own_or_new \
    _own_update _own_update_like _own_clear _no_attributes _dict_of_any _vars_of_any _missing";

/// What the results of the parsers in `argparse` need. Other modules of the library make some, too.
const OF_PARSERS: &str = "_with _attributes_of _take_argument _take_argument_or _argument _argument_or \
    _has_argument _drop_argument";

/// What a `Flag` or an `IntFlag` needs.
const FLAGS: &str = "_flag_start _flag_all _flag_singles _flag_parts _flag_name _flag_repr _flag_str _flag_len \
    _flag_strict _flag_whole _flag_conform _flag_kept";

/// The modules that find attributes by their names, for programs that say this word.
const FINDERS: &[(&str, &str)] = &[("argparse", ""), ("string", "Formatter")];

/// What every exception has and few programs look at, with what that needs.
const OF_ERRORS: [&str; 26] = [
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

/// What keeps the arguments of exceptions.
const ARGUMENTS: &str = "_arguments _make_texts";

/// What the text of a program has if it reads files as text.
const READING: [&str; 5] = ["open", "read", "input", "stdin", "File"];

/// What the parser makes of something that has another name in a program.
const OTHER_NAMES: &[(&str, &str)] = &[
    ("singledispatch", "_no_version"),
    ("deprecated", "_deprecated"),
    ("copy", "_missing RefuseLater _refused"),
    ("except*", "_Star _again _anew goes_on error takes splits part adds ends"),
    ("except *", "_Star _again _anew goes_on error takes splits part adds ends"),
    ("getattr", BY_NAME),
    ("hasattr", BY_NAME),
    ("setattr", BY_NAME),
    ("setattr", "_frozen"),
    ("delattr", BY_NAME),
    ("delattr", "_frozen"),
    ("str(", "_bytes_decode"),
    (".object", "_decode_object _encode_object _translate_object"),
    ("sys.path.", "_folders"),
    ("UnicodeDecodeError(", "_decode_error"),
    ("UnicodeEncodeError(", "_encode_error"),
    ("UnicodeTranslateError(", "_translate_error"),
    ("IO", "TextIOWrapper TextIOBase BufferedIOBase"),
    ("open", "TextIOWrapper TextIOBase"),
    ("BinaryIO", "BufferedIOBase"),
    ("from_iterable", "_from_iterable"),
    ("DefaultDict", "defaultdict"),
    ("Deque", "deque"),
    ("FrozenSet", "frozenset"),
    ("exit", "SystemExit"),
    ("assert_never", "_assert_never"),
    ("match", "_without"),
    ("sum(", "_sum_of _sum_own"),
    ("int", "_whole_of"),
    ("float", "_real_of"),
    ("zip(*", "_zip_rows _zip_of _unzip _unzip_lists"),
    ("strict=", "_zip_strict"),
    ("gather(", "_gather_apart"),
    ("def __eq__", "_is_in _is_not_in _find_equal _count_equal _remove_equal"),
    ("def __getitem__", "_each_by_place _each_back _dict_of _update_by_keys"),
    ("def __iter__", "_is_among _is_not_among"),
    ("def __getitem__", "_is_among _is_not_among"),
    ("max(", "_largest"),
    ("min(", "_smallest"),
    ("key=", "_largest_by _smallest_by"),
    ("Iterable", "_Iterable"),
    ("Hashable", "_Hashable"),
    ("Container", "_Container"),
    ("Reversible", "_Reversible"),
    ("KeysView", "_KeysView"),
    ("ItemsView", "_ItemsView"),
    ("ValuesView", "_ValuesView"),
    ("SupportsAbs", "_SupportsAbs"),
    ("SupportsRound", "_SupportsRound"),
    ("Collection", "_Collection"),
    ("Sequence", "_Sequence _MutableSequence"),
    ("Mapping", "_Mapping _MutableMapping"),
    ("Set", "_Set _MutableSet"),
    ("yield", "_Iterator"),
    ("Iterator[", "_Iterator"),
    ("Counter", "_Iterator"),
    ("OrderedDict", "_Iterator"),
    ("defaultdict", "_Iterator"),
    ("Generator", "_Generator"),
    ("async def", "_Coroutine"),
    ("Coroutine[", "_Coroutine"),
    ("Awaitable[", "_Awaitable _Coroutine"),
    ("AsyncIter", "_AsyncIterable _AsyncIterator _AsyncGenerator"),
    ("AsyncGenerator", "_AsyncGenerator"),
    ("anext(", "__anext__ _anext_or"),
    ("def __anext__", "_AsyncIterator"),
    ("AsyncContextManager", "_AsyncContextManager"),
    ("asynccontextmanager", "_AsyncManager _AsyncContextManager _AsyncGenerator"),
    ("aclosing", "_AsyncContextManager"),
    ("__await__", "_Awaitable _Coroutine"),
    ("iter(", "_iter _Iterator _iter_of"),
    ("reversed(", "_reversed _Iterator _reversed_of"),
    ("__iter__()", "_iter _Iterator _iter_of"),
    ("__reversed__()", "_reversed _Iterator _reversed_of"),
    ("fromkeys", "_dict_fromkeys"),
    ("UserDict", "_dict_of _update_by_keys"),
    ("environ", "_dict_of _update_by_keys keys"),
    ("ChainMap", "_dict_of _update_by_keys"),
    ("Weak", "_dict_of _update_by_keys"),
    ("asdict", "_asdict_of_any"),
    ("astuple", "_astuple_of_any"),
    ("type(", "_text_of_type"),
    ("__class__", "_text_of_type"),
    ("atexit", "_run_exitfuncs"),
    ("install(", "_installed_text"),
    ("this", "_zen"),
    ("antigravity", "_fly"),
    ("make_option", "_alone"),
    ("Option", "_alone"),
    ("print,", "_print"),
    // `print` calls this.
    ("file=", "write"),
    ("keys", "_dict_keys _keys_of"),
    ("values", "_dict_values _values_of"),
    ("items", "_dict_items _items_of"),
    // `log.info(text, values)` looks into any dictionary.
    ("logging", "_dict_items"),
    ("breakpoint(", "_breakpoint"),
    ("locals()", "_locals"),
    ("vars(", "_locals"),
    ("vars", OF_OBJECT),
    ("vars", BY_NAME),
    ("dir(", "_dir _dir_of_class _add_names"),
    ("__dir__", "_dir_by_class _dir_by_python _names_of _add_names"),
    ("__dict__", OF_OBJECT),
    ("__dict__", BY_NAME),
    ("frozendict.fromkeys", "_frozen_dict"),
    ("operator", "_index _length_hint"),
    ("countOf", "_count_of"),
    ("indexOf", "_index_of"),
    ("sys.__std", "stdin stdout stderr"),
    ("MappingProxyType", "mappingproxy"),
    ("SimpleNamespace", "_attributes_of"),
    ("SimpleNamespace", BY_NAME),
    ("TextIOWrapper(", "_text_wrapper"),
    ("ContextDecorator", "wraps Callable Coroutine _Coroutine Never _no_result"),
    ("__index__", "_index"),
    ("__trunc__", "_trunc"),
    ("__floor__", "_floor"),
    ("__ceil__", "_ceil"),
    ("__complex__", "_complex"),
    ("complex(", "__complex__"),
    ("SupportsComplex", "complex"),
    ("__divmod__", "divmod"),
    ("__contains__", "_contains"),
    ("__setitem__", "_set_item"),
    ("__delitem__", "_delete_item"),
    ("__radd__", "_add_to"),
    ("__rmul__", "_multiply"),
    ("__rsub__", "_right_sub"),
    ("__rtruediv__", "_right_truediv"),
    ("__rfloordiv__", "_right_floordiv"),
    ("__rmod__", "_right_mod"),
    ("__rpow__", "_right_pow"),
    ("__rand__", "_right_and"),
    ("__ror__", "_right_or"),
    ("__rxor__", "_right_xor"),
    ("__rlshift__", "_right_lshift"),
    ("__rrshift__", "_right_rshift"),
    ("__rdivmod__", "_right_divmod divmod"),
    ("__iadd__", "_add_in_place"),
    ("__imul__", "_multiply_in_place"),
    ("__ior__", "_or_in_place"),
    ("__iand__", "_and_in_place"),
    ("__isub__", "_subtract_in_place"),
    ("__ixor__", "_xor_in_place"),
    ("__init_subclass__", "_init_subclass"),
    ("Flag", FLAGS),
    (".args", "_arguments"),
    ("Enum", "_told_apart"),
    ("_missing_", "_no_member _flag_table _flag_known _flag_noted _flag_number _flag_found"),
    ("__buffer__", "_buffer_of _bytes_of_buffer _bytearray_of_buffer"),
    ("Buffer", "_buffer_of _bytes_of_buffer _bytearray_of_buffer"),
];

/// The name of a function in `bytes.py` says which method of which type it is.
pub(super) fn method(name: &str) -> Option<(Builtin, &str)> {
    let (of, method) = name.strip_prefix('_')?.split_once('_')?;
    let of = match of {
        "bytes" => Builtin::Bytes,
        "bytearray" => Builtin::ByteArray,
        "str" => Builtin::Str,
        "int" => Builtin::Int,
        "float" => Builtin::Float,
        // `bytes(...)` itself.
        "new" => Builtin::Type,
        _ => return None,
    };
    Some((of, method))
}

/// The names of all methods of `bytes`.
pub fn methods_of_bytes() -> impl Iterator<Item = &'static str> {
    let names = Source::library_text(Source::BYTES).lines().filter_map(|line| line.strip_prefix("def _bytes_"));
    names.filter_map(|line| line.split(['[', '(']).next())
}

/// The names of all methods that the class of the library at this place has for programs, also
/// of those that this one doesn't mention.
pub fn methods_of_class(source: &Source, class: Span) -> Vec<&str> {
    let mut all = vec![];
    parts(source, source.file_of(class.lo), &mut all, |_| true);
    let is_it = |part: &Part| part.class.is_none() && part.span.lo <= class.lo && class.hi <= part.span.hi;
    let class = all.iter().position(is_it);
    all.iter().filter(|part| part.class.is_some() && part.class == class).flat_map(|part| part.names.clone()).collect()
}

/// Whether text or a number has this method in the file with those of `bytes`.
pub(super) fn is_in_bytes(method: &str) -> bool {
    matches!(method, "encode" | "translate" | "maketrans" | "to_bytes" | "from_bytes")
        || matches!(method, "as_integer_ratio" | "conjugate" | "hex" | "fromhex" | "from_number")
}

/// Whether there seem to be files with bytes in a program: it has a name of theirs, or a mode.
fn opens_bytes(text: &str) -> bool {
    let is_mode = |(at, _): (usize, &str)| {
        let mut before = text[..at].bytes().rev().skip_while(|b| b"rwax+".contains(b));
        let mut after = text[at + 1..].bytes().skip_while(|b| b"rwax+".contains(b));
        let quotes = [before.next(), after.next()];
        quotes[0] == quotes[1] && matches!(quotes[0], Some(b'"' | b'\''))
    };
    ["BinaryIO", "BytesIO", "Buffered", "bytes", ".buffer", "FileIO", "RawIOBase", "buffering"]
        .iter()
        .any(|name| text.contains(name))
        || text.match_indices('b').any(is_mode)
}

/// Where a word of the library stands.
enum Named<'t> {
    ForCompiler,
    Alone,
    /// After the dot of this, which is empty if it isn't a name.
    After(&'t str),
}

/// Whether a part of the library makes bytes, or says that a function of the runtime does.
fn makes_bytes(text: &str) -> bool {
    ["bytes(", "bytearray(", "b\"", "-> bytes", "-> bytearray", "[bytes"].iter().any(|made| text.contains(made))
}

/// Every word in a text that could be a name.
pub(super) fn words(text: &str) -> impl Iterator<Item = &str> {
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
fn needs(text: &str) -> impl Iterator<Item = (&str, Named<'_>)> {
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

/// After an import of names that a file of the library has from another one, which has nothing for
/// programs without any of these names.
const IF_NAMED: &str = "  # if named";

/// Everything on the first level of a file. Returns the files that it imports. `is_named` says
/// whether the program has a name.
fn parts<'a>(source: &'a Source, file: usize, all: &mut Vec<Part<'a>>, is_named: impl Fn(&str) -> bool) -> Vec<usize> {
    let add = |all: &mut Vec<Part>, lo| {
        all.push(Part { names: vec![], span: Span::new(lo, lo), file, class: None, module: None });
    };
    let is_no_name = |c: char| !c.is_ascii_alphanumeric() && !matches!(c, '_' | ',' | ' ');
    let (text, start) = (source.text_of(file), source.range(file).start);
    let (first, mut at, mut is_decorated, mut imports) = (all.len(), 0, false, vec![]);
    for line in text.split_inclusive('\n') {
        let lo = (start + at) as u32;
        at += line.len();
        let begins = line.as_bytes()[0];
        if !begins.is_ascii_alphabetic() && !matches!(begins, b'_' | b'@') {
            continue;
        }
        let line = match line.trim_end().strip_suffix(IF_NAMED) {
            Some(line) if line.split(" import ").skip(1).flat_map(words).any(&is_named) => line,
            Some(_) => {
                // It still ends the part before it, but no word leads here.
                add(all, lo);
                continue;
            }
            None => line,
        };
        if !std::mem::replace(&mut is_decorated, begins == b'@') {
            add(all, lo);
        }
        let Some((part, before)) = all.split_last_mut() else { unreachable!("one was just added") };
        part.names = match line.split_once("import ") {
            Some((from, names)) if from.is_empty() || from.starts_with("from ") => {
                let module = from.strip_prefix("from ").unwrap_or(names).trim();
                part.module = source.module(module).filter(|&file| Source::is_library(file));
                imports.extend(part.module);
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
    let mut end = source.range(file).end as u32;
    for part in all[first..].iter_mut().rev() {
        part.span.hi = std::mem::replace(&mut end, part.span.lo);
    }
    for class in first..all.len() {
        let is_class = |line: &str| line.starts_with("class ") && !line.contains("(Protocol");
        if source.snippet(all[class].span).lines().find(|line| !line.starts_with('@')).is_some_and(is_class) {
            methods(source, class, all);
        }
    }
    imports
}

/// The methods of a class that the program only needs if somebody mentions their names. That
/// isn't so for names that start with `_`, which are for Python or for the library itself. Only the
/// `__del__` of a collection is just for programs that have one too, and can see in which order
/// objects go away, a `__complex__` for those with complex numbers, and the attributes of exceptions
/// for those that look at them.
fn methods<'a>(source: &'a Source, class: usize, all: &mut Vec<Part<'a>>) {
    let Part { span, file, .. } = all[class];
    let add = |all: &mut Vec<Part<'a>>, name: &'a str, span: Span| {
        all.push(Part { names: vec![name], span, file, class: Some(class), module: None });
    };
    // Files write what is left when they go away.
    let is_rare = |name: &str| match name {
        "__del__" => source.files()[file].module == "collections",
        name => name == "__complex__" || OF_ERRORS.contains(&name),
    };
    let (mut at, mut start, mut open) = (span.lo, None, None);
    for line in source.snippet(span).split_inclusive('\n') {
        let lo = at;
        at += line.len() as u32;
        let call = line.trim_start().strip_prefix("self.").and_then(|rest| rest.split('(').next());
        if let Some(call) = call.filter(|name| RARE_LINES.contains(name)) {
            if let Some(name) = open {
                let span = Span::new(start.replace(at).unwrap_or(lo), lo);
                add(all, name, span);
            }
            add(all, call, Span::new(lo, at));
        }
        // Everything else goes on with what is above it.
        let Some(member) = line.strip_prefix("    ").filter(|rest| !rest.starts_with([' ', ')', ']', '\n'])) else {
            continue;
        };
        if let Some(name) = open.take() {
            let span = Span::new(start.take().unwrap_or(lo), lo);
            add(all, name, span);
        }
        if member.starts_with('@') {
            start.get_or_insert(lo);
        } else {
            let member = member.strip_prefix("async ").unwrap_or(member);
            let name = member.strip_prefix("def ").and_then(|rest| words(rest).next());
            let name = name.or(member.split_once(": ").map(|(name, _)| name).filter(|name| is_rare(name)));
            // Many programs have some `args`, few mean those of an exception, and fewer set them.
            let is_setter = || source.snippet(Span::new(start.unwrap_or(lo), lo)).contains(".setter");
            let name = name.map(|name| match name {
                "args" if file == Source::PRELUDE && is_setter() => "_make_texts",
                "args" if [Source::PRELUDE, Source::FUNCTIONS].contains(&file) => "_arguments",
                _ => name,
            });
            open = name.filter(|name| !name.starts_with('_') || is_rare(name));
            start = open.and(start.or(Some(lo)));
        }
    }
    if let (Some(name), Some(start)) = (open, start) {
        add(all, name, Span::new(start, span.hi));
    }
}

/// What a file has for others.
pub(super) fn names(source: &Source, file: usize) -> Vec<&str> {
    let mut all = vec![];
    parts(source, file, &mut all, |_| true);
    all.retain(|part| {
        if part.class.is_some() {
            return false;
        }
        !source.snippet(part.span).trim_end().ends_with(": ...")
    });
    let others: Vec<&str> = source.of_other_system(file).collect();
    let is_there = |name: &&str| !name.starts_with('_') && !others.contains(name);
    all.into_iter().flat_map(|part| part.names).filter(is_there).collect()
}

impl Parser<'_> {
    /// Finds out what of these files, and of those that they import, the program needs.
    pub(super) fn find_needed(&mut self, files: &[usize]) {
        let (source, mut all) = (self.source, vec![]);
        let mut read = vec![Source::PRELUDE, Source::FUNCTIONS];
        let own = (0..source.files().len()).filter(|&file| !Source::is_library(file));
        let any_file_has = |is_there: fn(&str) -> bool| own.clone().any(|file| is_there(source.text_of(file)));
        // The class of a template string is needed without its name being there.
        let templates = files.iter().copied().find(|&file| source.files()[file].module == "string.templatelib");
        let has_any = templates.is_some()
            || any_file_has(|text| values::has_any(text) || text.contains(".args") || values::asks_by_name(text))
            || source.needs_arguments();
        read.extend(has_any.then_some(Source::ANY));
        self.has_hooks = any_file_has(values::has_hooks) || source.needs_classes();
        self.calls_members =
            any_file_has(|text| text.contains("__call__") && (text.contains("Enum") || text.contains("Flag")));
        self.tree.has_guards = any_file_has(|text| text.contains("TypeIs") || text.contains("TypeGuard"));
        self.has_set_name = any_file_has(|text| text.contains("__set_name__"));
        self.tree.has_proxies = any_file_has(|text| text.contains("weakref") && text.contains("proxy"));
        self.has_spaces = any_file_has(|text| text.contains("SimpleNamespace") || text.contains("argparse"));
        let makes_error = |file: usize| {
            ["DecodeError(", "EncodeError(", "TranslateError("].iter().any(|name| source.text_of(file).contains(name))
        };
        read.extend(own.clone().any(makes_error).then_some(Source::BYTES));
        let has_values = own.clone().any(|file| values::has_some(source.text_of(file))) || source.needs_classes();
        read.extend(has_values.then_some(Source::VALUES));
        let mut based = own.clone().flat_map(|file| based::names_for(source.text_of(file))).peekable();
        read.extend(based.peek().is_some().then_some(Source::BASED));
        let based: Vec<&str> = based.collect();
        read.extend(files);
        let parsers = source.module("argparse");
        let finders = FINDERS.iter().filter(|(_, word)| own.clone().any(|file| source.text_of(file).contains(word)));
        let finders: Vec<usize> = finders.filter_map(|(module, _)| source.module(module)).collect();
        let (mut at, first) = (0, read.len());
        while let Some(&file) = read.get(at) {
            if !read[..at].contains(&file) {
                read.extend(parts(source, file, &mut all, |name| {
                    own.clone().any(|own| source.text_of(own).contains(name))
                }));
                read.extend([Source::ANY, Source::VALUES].into_iter().filter(|_| finders.contains(&file)));
                read.extend(Some(Source::BYTES).filter(|&bytes| file == Source::IO || file > bytes));
            }
            at += 1;
        }
        // Classes don't have what is only there on another system.
        let elsewhere: Vec<(usize, &str, &str)> = (read.iter())
            .flat_map(|&file| source.of_other_system(file).map(move |name| (file, name)))
            .filter_map(|(file, name)| name.split_once('.').map(|(class, member)| (file, class, member)))
            .collect();
        let is_here = |part: &Part| match part.class {
            Some(class) if !elsewhere.is_empty() => {
                !elsewhere.contains(&(part.file, all[class].names[0], part.names[0]))
            }
            _ => true,
        };
        // The methods of `bytes` wait until there can be some. Many files have them if the program wants that.
        let mut has_bytes = read[..first].contains(&Source::BYTES)
            || read.contains(&Source::IO) && own.clone().any(|file| opens_bytes(source.text_of(file)));
        let mut waiting = vec![];
        let mut named: HashMap<&str, Vec<usize>> = HashMap::new();
        // Most words are none of these. A few bits of each are enough to see that.
        let mut hints = [0u64; 64];
        let hint = |word: &str| {
            let bytes = word.as_bytes();
            let mixed = bytes[0] as usize * 31 + bytes[bytes.len() - 1] as usize * 7 + bytes.len();
            (mixed / 64 % 64, 1u64 << (mixed % 64))
        };
        for (index, part) in all.iter().enumerate().filter(|(_, part)| is_here(part)) {
            // Everybody calls a method of `bytes` by another name.
            let methods = part.names.iter().filter(|_| part.file == Source::BYTES).filter_map(|name| method(name));
            for name in part.names.iter().copied().chain(methods.map(|(_, name)| name)) {
                named.entry(name).or_default().push(index);
                let (at, bit) = hint(name);
                hints[at] |= bit;
            }
        }
        let mut needed = vec![false; all.len()];
        let mut open = vec![];
        let mut look_for = |word: &str, files: Option<&[usize]>, open: &mut Vec<usize>| {
            let (at, bit) = hint(word);
            if hints[at] & bit != 0
                && let Some(found) = named.get(word)
            {
                let found = found.iter().filter(|&&part| all[part].is_known(files));
                open.extend(found.filter(|&&part| !std::mem::replace(&mut needed[part], true)));
            }
        };
        // The methods of each class, and which of them somebody mentions before the class itself.
        let mut methods: HashMap<usize, Vec<usize>> = HashMap::new();
        let is_inside = |part: &Part| part.class.is_some_and(|class| part.span.lo < all[class].span.hi);
        for (index, part) in all.iter().enumerate().filter(|(_, part)| is_inside(part)) {
            methods.entry(part.class.unwrap_or_default()).or_default().push(index);
        }
        let (mut is_read, mut early) = (vec![false; all.len()], vec![]);
        // Who imports `os` can say `os.path` too.
        let is_within = |inner: usize, outer: usize| {
            source
                .shown_module(inner)
                .strip_prefix(source.shown_module(outer))
                .is_some_and(|rest| rest.starts_with('.'))
        };
        let (direct, others) = read.split_at(first);
        let within = others.iter().filter(|&&inner| direct.iter().any(|&outer| is_within(inner, outer)));
        let direct: Vec<usize> = direct.iter().chain(within).copied().collect();
        for word in own.clone().flat_map(|file| words(source.text_of(file))) {
            look_for(word, Some(&direct), &mut open);
        }
        let mut look = |text: &str, open: &mut Vec<usize>| words(text).for_each(|word| look_for(word, None, open));
        // The checker finds out which of these somebody calls.
        for name in all.iter().filter(|part| part.file == Source::ANY).flat_map(|part| &part.names) {
            look(name, &mut open);
        }
        source.packed().iter().for_each(|packed| look(&packed.name, &mut open));
        for used in &self.used {
            match used {
                Used::Kind(_) => {}
                Used::Trace(_) => look("__traceback__", &mut open),
                Used::Part(name) => look(name, &mut open),
            }
        }
        let any_file = |is_there: fn(&str) -> bool| own.clone().any(|file| is_there(source.text_of(file)));
        let sets_args = |text: &str| ["self.args = ", "self.args: "].iter().any(|written| text.contains(written));
        let is_set = any_file(|text| text.contains("setattr("))
            || read.iter().any(|&file| file != Source::PRELUDE && sets_args(source.text_of(file)));
        if source.needs_arguments() || is_set && any_file(|text| text.contains(".args")) {
            look(ARGUMENTS, &mut open);
        }
        if any_file(|text| text.contains(".args") && READING.iter().any(|word| text.contains(word))) {
            look("_take_parts", &mut open);
        }
        if parsers.is_some_and(|file| read.contains(&file)) {
            look(OF_PARSERS, &mut open);
        }
        if finders.iter().any(|file| read.contains(file)) {
            look(BY_NAME, &mut open);
        }
        if templates.is_some() {
            look("Template Interpolation", &mut open);
        }
        if any_file(values::keeps_range) {
            look("_range", &mut open);
        }
        if any_file(values::has_any_class) {
            look("_type", &mut open);
        }
        if source.needs_classes() {
            look(
                "_HeldClass _held_class _kind_of_held _module_of_held _type_of_held _is_instance _is_subclass",
                &mut open,
            );
            look(BY_NAME, &mut open);
            if any_file(values::has_any) || source.needs_any() {
                look("_is_instance_of_any _is_subclass_of_any _as_any", &mut open);
            }
        }
        if any_file(values::has_descriptors) {
            look("_no_descriptor", &mut open);
            look(BY_NAME, &mut open);
        }
        if files.contains(&Source::VALUES) || any_file(|text| text.contains("Ellipsis")) {
            look("_Ellipsis slice", &mut open);
        }
        if files.contains(&Source::VALUES) || any_file(|text| text.contains("compile")) {
            look("_code_object", &mut open);
        }
        if files.contains(&Source::ENUMS) {
            look("_Enum", &mut open);
            for name in ["_IntEnum", "_StrEnum", "_Flag", "_IntFlag"] {
                if own.clone().any(|file| words(source.text_of(file)).any(|word| word == &name[1..])) {
                    look(name, &mut open);
                }
            }
        }
        if any_file(values::has_imaginary) {
            look("complex", &mut open);
        }
        if any_file(values::has_complex) {
            // A list of them can have something that is equal to an `int`.
            let names = "_is_in _is_not_in _find_equal _count_equal _remove_equal".split(' ');
            let names = names.chain(any_file(|text| text.contains("sum(")).then_some("_sum_complex"));
            names.for_each(|name| look(name, &mut open));
        }
        based.into_iter().for_each(|name| look(name, &mut open));
        if !self.kept_parts.all.is_empty() {
            look("_iter _Iterator _iter_of _is_among _is_not_among", &mut open);
        }
        self.has_tables = any_file(fields::asks_for_fields);
        if self.has_tables {
            look("Field MISSING _fields_in", &mut open);
            look(BY_NAME, &mut open);
        }
        self.sets_output = any_file(|text| redirected::output_set(text).is_some());
        if self.sets_output {
            look(redirected::NAMES, &mut open);
        }
        let own = (0..source.files().len()).filter(|&file| !Source::is_library(file));
        self.replaced = own.clone().flat_map(|file| replaced::all_in(source.text_of(file))).collect();
        self.replaced.iter().for_each(|one| look(one.names, &mut open));
        if files.iter().any(|&file| source.files()[file].module == opened::RAW) {
            // An object that writes to another file has a `__del__`, and that makes a program larger.
            for (class, name) in opened::NAMES {
                if own.clone().any(|file| source.text_of(file).contains(class)) {
                    look(name, &mut open);
                }
            }
        }
        for (written, names) in OTHER_NAMES {
            let is_there = |file: usize| !Source::is_library(file) && source.text_of(file).contains(written);
            if (0..source.files().len()).any(is_there) {
                look(names, &mut open);
            }
        }
        let has_views = any_file(values::has_views);
        let takes_view = |part: &Part| {
            let head = source.snippet(part.span).lines().next();
            part.file != Source::VALUES && head.is_some_and(|line| line.contains("memoryview"))
        };
        let mut inner_ones = vec![];
        while let Some(part) = open.pop() {
            if !has_views && takes_view(&all[part]) {
                continue;
            }
            let Part { file, class, module, .. } = all[part];
            if file == Source::BYTES && !has_bytes {
                waiting.push(part);
                continue;
            }
            if class.is_some_and(|class| !is_read[class]) {
                early.push(part);
                continue;
            }
            is_read[part] = true;
            // The module that a path in this file leads to. Those inside of others, like `os.path`, are there
            // once the outer one has imported something from them.
            let mut module_of = |path: &str, open: &mut Vec<usize>| {
                let (name, inside) = path.split_once('.').unwrap_or((path, ""));
                let of_file = named.get(name)?.iter().map(|&at| &all[at]).filter(|part| part.file == file);
                let mut imports = of_file.filter(|part| source.snippet(part.span).starts_with("import "));
                let module = imports.find_map(|part| part.module)?;
                if inside.is_empty() {
                    return Some(module);
                }
                let inner = source.module(&format!("{}.{inside}", source.files()[module].module));
                let Some(inner) = inner.filter(|&file| Source::is_library(file)) else { return Some(module) };
                if !inner_ones.contains(&inner) {
                    inner_ones.push(inner);
                    open.extend(all.iter().position(|part| part.file == module && part.module == Some(inner)));
                }
                Some(inner)
            };
            let mut look_in = |lo: u32, hi: u32| {
                let text = source.snippet(Span::new(lo, hi));
                has_bytes |= file > Source::BYTES && makes_bytes(text) || module == Some(Source::BYTES);
                if text.contains("file=") {
                    // `print` calls this.
                    look_for("write", None, &mut open);
                }
                for (word, stands) in needs(text) {
                    let of = match stands {
                        Named::ForCompiler => {
                            look_for(word, None, &mut open);
                            continue;
                        }
                        Named::Alone => module.or(Some(file)),
                        Named::After(path) => module_of(path, &mut open),
                    };
                    look_for(word, Some(of.as_slice()), &mut open);
                }
            };
            let mut lo = all[part].span.lo;
            for method in methods.get(&part).into_iter().flatten().map(|&method| all[method].span) {
                look_in(std::mem::replace(&mut lo, method.hi), method.lo);
            }
            look_in(lo, all[part].span.hi);
            open.extend(early.extract_if(.., |waits| all[*waits].class == Some(part)));
            if has_bytes {
                open.append(&mut waiting);
            }
        }
        let is_unseen = |(index, part): &(usize, &Part)| {
            !is_read[*index] && part.names.first().is_some_and(|name| OF_ERRORS.contains(name))
        };
        self.unseen = all.iter().enumerate().filter(is_unseen).map(|(_, part)| part.span).collect();
        self.unseen.sort_unstable_by_key(|span| span.lo);
        self.needed = vec![vec![]; Source::IMPORTED];
        // The exceptions have functions for themselves, and others can have the same names.
        let is_alone = |part: &Part| part.file == Source::PRELUDE && !source.snippet(part.span).starts_with("class ");
        for (index, part) in all.iter().enumerate().filter(|(index, part)| is_read[*index] && !is_inside(part)) {
            if is_alone(part) {
                continue;
            }
            let methods = methods.get(&index).into_iter().flatten();
            let left_out = methods.filter(|&&method| !is_read[method]).map(|&method| all[method].span).collect();
            self.needed[part.file].push((part.span, left_out));
        }
    }

    /// Reads what the program needs of the file that this is in.
    pub(super) fn needed_parts(&mut self) -> Result<()> {
        for (part, left_out) in std::mem::take(&mut self.needed[self.file]) {
            self.lexer = Lexer::starting_at(self.source, self.file, part.lo, left_out);
            self.tok = self.lexer.next(&mut self.tree.symbols);
            self.ahead = self.lexer.next(&mut self.tree.symbols);
            while self.tok.lo < part.hi && self.tok.kind != Kind::End {
                self.statement()?;
            }
        }
        Ok(())
    }
}

/// The classes of a module that have another name in Python.
const SHOWN: [(&str, &[(&str, &str)]); 11] = [
    ("argparse", &[("_InputType", "FileType"), ("_OutputType", "FileType")]),
    ("asyncio", &[("_AsCompleted", "_AsCompletedIterator"), ("_Gathering", "_GatheringFuture")]),
    (
        "collections",
        &[("_OrderedKeys", "odict_keys"), ("_OrderedValues", "odict_values"), ("_OrderedItems", "odict_items")],
    ),
    ("csv", &[("_Dialect", "Dialect"), ("_Reader", "reader"), ("_Writer", "writer")]),
    ("dbm", &[("_DbmError", "error")]),
    ("decimal", &[("_LocalContext", "ContextManager")]),
    (
        "functools",
        &[
            ("_CacheInfo", "CacheInfo"),
            ("_Cached0", "_lru_cache_wrapper"),
            ("_Cached1", "_lru_cache_wrapper"),
            ("_Cached2", "_lru_cache_wrapper"),
            ("_Cached3", "_lru_cache_wrapper"),
            ("_Key", "KeyWrapper"),
            ("_LastCached0", "_lru_cache_wrapper"),
            ("_LastCached1", "_lru_cache_wrapper"),
            ("_LastCached2", "_lru_cache_wrapper"),
            ("_LastCached3", "_lru_cache_wrapper"),
        ],
    ),
    ("itertools", &[("_Group", "_grouper"), ("_Groups", "groupby"), ("_Tee", "_tee")]),
    ("os", &[("_Entries", "ScandirIterator")]),
    ("pathlib", &[("_CopyError", "OSError"), ("_Parents", "_PathParents")]),
    (
        "sys",
        &[
            ("_FloatInfo", "float_info"),
            ("_HashInfo", "hash_info"),
            ("_IntInfo", "int_info"),
            ("_VersionInfo", "version_info"),
        ],
    ),
];

/// What Python calls a class that has another name in the library.
pub(super) fn shown(source: &Source, file: usize, name: &str) -> Option<&'static str> {
    let of_file = SHOWN.iter().find(|(module, _)| source.module(module) == Some(file))?;
    of_file.1.iter().find(|(own, _)| *own == name).map(|names| names.1)
}
