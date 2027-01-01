//! The library, of which a program only gets what it mentions.
//!
//! Most of it consists of functions that don't know each other. So before anything of it is
//! read, this looks at which of its names are in the text of the program, and at what the parts
//! that these mean need themselves. Everything else costs nothing.

use super::*;
use std::collections::HashMap;
use std::ops::Range;
use typhon_base::library::{FILES, Name, Need, Part, SET_ARGUMENTS};
pub(super) use typhon_base::parts::words;
use typhon_base::parts::{self, Named};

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
    let (of, method) = parts::method(name)?;
    let of = match of {
        "bytes" => Builtin::Bytes,
        "bytearray" => Builtin::ByteArray,
        "str" => Builtin::Str,
        "int" => Builtin::Int,
        "float" => Builtin::Float,
        // `bytes(...)` itself.
        _ => Builtin::Type,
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
pub fn methods_of_class(source: &Source, class: Span) -> Vec<&'static str> {
    let file = source.file_of(class.lo);
    let [first_level, methods] = Part::of_file(file);
    let mut all: Vec<Part> = first_level.collect();
    let is_it = |part: &&Part| {
        let span = span_of(source, **part);
        part.class().is_none() && span.lo <= class.lo && class.hi <= span.hi
    };
    let class = all.iter().find(is_it).copied();
    all.extend(methods);
    all.into_iter().filter(|part| part.class().is_some() && part.class() == class).flat_map(Part::names).collect()
}

/// Where a part of the library is. Those behind the functions for the formats of `struct` move.
pub(super) fn span_of(source: &Source, part: Part) -> Span {
    let start = source.range(part.file()).start - FILES[part.file() - Source::PRELUDE].1;
    let place = part.place();
    Span::new((start + place.start) as u32, (start + place.end) as u32)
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

/// What a file has for others.
pub(super) fn names(source: &Source, file: usize) -> Vec<&'static str> {
    let [first_level, _] = Part::of_file(file);
    let own = first_level.filter(|part| part.class().is_none() && !part.text().trim_end().ends_with(": ..."));
    let others: Vec<&str> = source.of_other_system(file).collect();
    own.flat_map(Part::names).filter(|name| !name.starts_with('_') && !others.contains(name)).collect()
}

/// Finds everything that is needed, starting with what a program mentions.
struct Search<'s> {
    source: &'s Source,
    /// The files that something may be needed of.
    is_in: [bool; Source::IMPORTED],
    /// Whether something that it needs has an `Any`.
    has_any: bool,
    /// Whether the program can have bytes, and whether it has a `memoryview`.
    has_bytes: bool,
    has_views: bool,
    /// The functions and classes for the formats of `struct` that this program has, the file they are in,
    /// where their text starts, and what their names mean. Their numbers come after those of all others.
    packed: Vec<parts::Part<'s>>,
    packed_file: usize,
    packed_start: usize,
    packed_names: HashMap<&'s str, Vec<usize>>,
    /// Which parts something leads to, and which of those are really needed.
    is_found: Vec<bool>,
    is_needed: Vec<bool>,
    /// Which names have led to every method that they can mean.
    is_known: Vec<bool>,
    open: Vec<usize>,
}

impl<'s> Search<'s> {
    fn new(source: &'s Source) -> Search<'s> {
        // An own `struct` of the program has none of them.
        let file = source.module("struct").filter(|&file| Source::is_library(file)).unwrap_or(Source::PRELUDE);
        let own = Source::library_text(file).len();
        let packed = parts::parts(&source.text_of(file)[own..], "struct");
        let mut packed_names: HashMap<&str, Vec<usize>> = HashMap::new();
        for (index, part) in packed.iter().enumerate() {
            part.names.iter().for_each(|name| packed_names.entry(name).or_default().push(Part::COUNT + index));
        }
        let count = Part::COUNT + packed.len();
        Search {
            source,
            is_in: [false; Source::IMPORTED],
            has_bytes: false,
            has_any: false,
            has_views: false,
            packed,
            packed_file: file,
            packed_start: source.range(file).start + own,
            packed_names,
            is_found: vec![false; count],
            is_needed: vec![false; count],
            is_known: vec![false; Name::COUNT],
            open: vec![],
        }
    }

    fn find(&mut self, part: usize) {
        if !std::mem::replace(&mut self.is_found[part], true) {
            self.open.push(part);
        }
    }

    /// The class of a part that is a method.
    fn class_of(&self, part: usize) -> Option<usize> {
        match Part::at(part) {
            Some(part) => part.class().map(Part::index),
            None => self.packed[part - Part::COUNT].class.map(|class| Part::COUNT + class),
        }
    }

    /// Finds what a word can mean where only the names of these files are known. Those of the first
    /// files are known everywhere, and nobody can say of which class a method is.
    fn look_for(&mut self, word: &str, files: impl Fn(usize) -> bool) {
        for part in Name::of(word).into_iter().flat_map(Name::parts) {
            let file = part.file();
            if self.is_in[file] && (part.class().is_some() || file <= Source::ENUMS || files(file)) {
                self.find(part.index());
            }
        }
        if !self.packed.is_empty() && self.is_in[self.packed_file] {
            for part in self.packed_names.get(word).cloned().unwrap_or_default() {
                if self.class_of(part).is_some() || files(self.packed_file) {
                    self.find(part);
                }
            }
        }
    }

    fn look(&mut self, text: &str) {
        words(text).for_each(|word| self.look_for(word, |_| true));
    }

    /// Goes on with what everything needs that is needed.
    fn follow(&mut self) {
        // Methods of `bytes` in a program that doesn't seem to have any, and those of classes that nobody
        // has needed yet.
        let (mut waiting, mut early) = (vec![], vec![]);
        while let Some(index) = self.open.pop() {
            let part = Part::at(index);
            if !self.has_views && part.is_some_and(|part| part.row().takes_view) {
                continue;
            }
            if !self.has_bytes && part.is_some_and(|part| part.file() == Source::BYTES) {
                waiting.push(index);
                continue;
            }
            if self.class_of(index).is_some_and(|class| !self.is_needed[class]) {
                early.push(index);
                continue;
            }
            self.is_needed[index] = true;
            match part {
                Some(part) => self.follow_part(part),
                None => self.follow_packed(index - Part::COUNT),
            }
            if part.is_none_or(|part| part.row().has_members) {
                let members = early.extract_if(.., |member| self.class_of(*member) == Some(index));
                self.open.append(&mut members.collect());
            }
            if self.has_bytes {
                self.open.append(&mut waiting);
            }
        }
    }

    fn follow_part(&mut self, part: Part) {
        self.has_bytes |= part.row().makes_bytes;
        self.has_any |= part.row().takes_any;
        for need in part.needs() {
            match need {
                Need::Part(part) if self.is_in[part.file()] => self.find(part.index()),
                Need::Part(_) => {}
                Need::Name(name) => {
                    if !std::mem::replace(&mut self.is_known[name.index()], true) {
                        self.look_for(name.text(), |_| false);
                    }
                }
            }
        }
    }

    /// The same for a part that is only in this program. It has no imports, so no other file is before a dot.
    fn follow_packed(&mut self, index: usize) {
        let whole = self.packed[index].place.clone();
        let methods = self.packed.iter().filter(|part| part.class == Some(index)).map(|part| part.place.clone());
        let methods: Vec<Range<usize>> = methods.chain(std::iter::once(whole.end..whole.end)).collect();
        let (source, mut lo) = (self.source, whole.start);
        for method in methods {
            let place = std::mem::replace(&mut lo, method.end)..method.start;
            let text = source.snippet(self.packed_span(place));
            self.has_bytes |= parts::makes_bytes(text);
            for (word, stands) in parts::needs(text) {
                let file = self.packed_file;
                self.look_for(word, |other| match stands {
                    Named::ForCompiler => true,
                    Named::Alone => other == file,
                    Named::After(_) => false,
                });
            }
        }
    }

    fn packed_span(&self, place: Range<usize>) -> Span {
        Span::new((self.packed_start + place.start) as u32, (self.packed_start + place.end) as u32)
    }

    /// What every exception has and this program doesn't look at.
    fn unseen(&self) -> Vec<Span> {
        let files = (Source::PRELUDE..Source::IMPORTED).filter(|&file| self.is_in[file]);
        let parts = files.flat_map(Part::of_file).flatten();
        let unseen = parts.filter(|part| part.row().is_of_errors && !self.is_needed[part.index()]);
        let mut all: Vec<Span> = unseen.map(|part| span_of(self.source, part)).collect();
        all.sort_unstable_by_key(|span| span.lo);
        all
    }

    /// For each file: what the program needs of it, and which methods it can do without there.
    fn needed(&self) -> Vec<Vec<(Span, Vec<Span>)>> {
        let mut all = vec![vec![]; Source::IMPORTED];
        for file in (Source::PRELUDE..Source::IMPORTED).filter(|&file| self.is_in[file]) {
            let [first_level, _] = Part::of_file(file);
            // The exceptions have functions for themselves, and others can have the same names.
            let is_alone = |part: Part| file == Source::PRELUDE && !part.row().is_class;
            for part in first_level.filter(|&part| self.is_needed[part.index()] && !is_alone(part)) {
                let left_out = part.methods().filter(|method| !self.is_needed[method.index()]);
                all[file].push((span_of(self.source, part), left_out.map(|part| span_of(self.source, part)).collect()));
            }
        }
        for (index, part) in self.packed.iter().enumerate().filter(|(_, part)| part.class.is_none()) {
            if self.is_needed[Part::COUNT + index] {
                let methods = self.packed.iter().enumerate().filter(|(_, part)| part.class == Some(index));
                let left_out = methods.filter(|(method, _)| !self.is_needed[Part::COUNT + method]);
                let left_out = left_out.map(|(_, part)| self.packed_span(part.place.clone())).collect();
                all[self.packed_file].push((self.packed_span(part.place.clone()), left_out));
            }
        }
        all
    }
}

impl Parser<'_> {
    /// Finds out what of these files, and of those that they import, the program needs. Whether that
    /// has an `Any`, and nobody has asked for what one needs.
    pub(super) fn find_needed(&mut self, files: &[usize]) -> bool {
        let source = self.source;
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
        let mut search = Search::new(source);
        let is_named = |part: Part| {
            !part.row().is_if_named
                || part.names().any(|name| own.clone().any(|own| source.text_of(own).contains(name)))
        };
        let (mut at, first) = (0, read.len());
        while let Some(&file) = read.get(at) {
            at += 1;
            if std::mem::replace(&mut search.is_in[file], true) {
                continue;
            }
            let [first_level, _] = Part::of_file(file);
            for (part, (name, module)) in first_level.filter_map(|part| Some((part, part.import()?))) {
                if !is_named(part) {
                    // No word leads here.
                    search.is_found[part.index()] = true;
                } else if source.module(name) == Some(module) {
                    read.push(module);
                }
            }
            read.extend([Source::ANY, Source::VALUES].into_iter().filter(|_| finders.contains(&file)));
            read.extend(Some(Source::BYTES).filter(|&bytes| file == Source::IO || file > bytes));
        }
        // The methods of `bytes` wait until there can be some. Many files have them if the program wants that.
        search.has_bytes = read[..first].contains(&Source::BYTES)
            || search.is_in[Source::IO] && own.clone().any(|file| opens_bytes(source.text_of(file)));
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
            search.look_for(word, |file| direct.contains(&file));
        }
        // The checker finds out which of these somebody calls.
        if search.is_in[Source::ANY] {
            let parts = Part::of_file(Source::ANY).into_iter().flatten();
            parts.flat_map(Part::names).for_each(|name| search.look(name));
        }
        source.packed().iter().for_each(|packed| search.look(&packed.name));
        for used in &self.used {
            match used {
                Used::Kind(_) => {}
                Used::Trace(_) => search.look("__traceback__"),
                Used::Part(name) => search.look(name),
            }
        }
        let any_file = |is_there: fn(&str) -> bool| own.clone().any(|file| is_there(source.text_of(file)));
        let sets_args = |&file: &usize| file != Source::PRELUDE && search.is_in[file];
        let is_set = any_file(|text| text.contains("setattr(")) || SET_ARGUMENTS.iter().any(sets_args);
        if source.needs_arguments() || is_set && any_file(|text| text.contains(".args")) {
            search.look(ARGUMENTS);
        }
        if any_file(|text| text.contains(".args") && READING.iter().any(|word| text.contains(word))) {
            search.look("_take_parts");
        }
        if parsers.is_some_and(|file| read.contains(&file)) {
            search.look(OF_PARSERS);
        }
        if finders.iter().any(|file| read.contains(file)) {
            search.look(BY_NAME);
        }
        if templates.is_some() {
            search.look("Template Interpolation");
        }
        if any_file(values::keeps_range) {
            search.look("_range");
        }
        if any_file(values::has_any_class) {
            search.look("_type");
        }
        if source.needs_classes() {
            search.look("_HeldClass _held_class _kind_of_held _module_of_held _type_of_held _is_instance _is_subclass");
            search.look(BY_NAME);
            if any_file(values::has_any) || source.needs_any() {
                search.look("_is_instance_of_any _is_subclass_of_any _as_any");
            }
        }
        if any_file(values::has_descriptors) {
            search.look("_no_descriptor");
            search.look(BY_NAME);
        }
        if files.contains(&Source::VALUES) || any_file(|text| text.contains("Ellipsis")) {
            search.look("_Ellipsis slice");
        }
        if files.contains(&Source::VALUES) || any_file(|text| text.contains("compile")) {
            search.look("_code_object");
        }
        if files.contains(&Source::ENUMS) {
            search.look("_Enum");
            for name in ["_IntEnum", "_StrEnum", "_Flag", "_IntFlag"] {
                if own.clone().any(|file| words(source.text_of(file)).any(|word| word == &name[1..])) {
                    search.look(name);
                }
            }
        }
        if any_file(values::has_imaginary) {
            search.look("complex");
        }
        if any_file(values::has_complex) {
            // A list of them can have something that is equal to an `int`.
            let names = "_is_in _is_not_in _find_equal _count_equal _remove_equal".split(' ');
            let names = names.chain(any_file(|text| text.contains("sum(")).then_some("_sum_complex"));
            names.for_each(|name| search.look(name));
        }
        based.into_iter().for_each(|name| search.look(name));
        if !self.kept_parts.all.is_empty() {
            search.look("_iter _Iterator _iter_of _is_among _is_not_among");
        }
        self.has_tables = any_file(fields::asks_for_fields);
        if self.has_tables {
            search.look("Field MISSING _fields_in");
            search.look(BY_NAME);
        }
        self.sets_output = any_file(|text| redirected::output_set(text).is_some());
        if self.sets_output {
            search.look(redirected::NAMES);
        }
        let own = (0..source.files().len()).filter(|&file| !Source::is_library(file));
        self.replaced = own.clone().flat_map(|file| replaced::all_in(source.text_of(file))).collect();
        self.replaced.iter().for_each(|one| search.look(one.names));
        if files.iter().any(|&file| source.files()[file].module == opened::RAW) {
            // An object that writes to another file has a `__del__`, and that makes a program larger.
            for (class, name) in opened::NAMES {
                if own.clone().any(|file| source.text_of(file).contains(class)) {
                    search.look(name);
                }
            }
        }
        for (written, names) in OTHER_NAMES {
            let is_there = |file: usize| !Source::is_library(file) && source.text_of(file).contains(written);
            if (0..source.files().len()).any(is_there) {
                search.look(names);
            }
        }
        search.has_views = any_file(values::has_views);
        search.follow();

        self.unseen = search.unseen();
        self.needed = search.needed();
        search.has_any && !search.is_in[Source::ANY]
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
