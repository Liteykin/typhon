//! Imports, and the files that they bring in.
//!
//! A file is read right where it is imported first, which is also when Python runs it. Its
//! statements become part of the program there. Only its names have to be told apart from
//! those of other files, so each file has its own table of what a name stands for. After
//! that, nothing else in the compiler has to know that there was more than one file.

use super::inner::Bound;
use super::*;
use std::collections::HashMap;

/// The modules that only mean something to the parser.
const KNOWN: [&str; 6] = ["abc", "builtins", "enum", "operator", "types", "typing"];

/// What `typing`, `enum`, `abc` and the like only have from other files.
const ELSEWHERE: [&str; 32] = [
    "FrozenSet",
    "Deque",
    "DefaultDict",
    "OrderedDict",
    "Counter",
    "Pattern",
    "Match",
    "TracebackType",
    "Sized",
    "Buffer",
    "Container",
    "Reversible",
    "MappingView",
    "KeysView",
    "ItemsView",
    "ValuesView",
    "SupportsInt",
    "SupportsFloat",
    "SupportsComplex",
    "SupportsBytes",
    "SupportsIndex",
    "SupportsAbs",
    "SupportsRound",
    "countOf",
    "indexOf",
    "EnumCheck",
    "UNIQUE",
    "CONTINUOUS",
    "NAMED_FLAGS",
    "bin",
    "show_flag_values",
    "get_cache_token",
];

/// The name of the file that is run.
pub(super) const MAIN: &str = "__main__";

/// Modules of the library that do something when Python reads them, each with the function for that.
const AT_IMPORT: [(&str, &str); 2] = [("this", "_zen"), ("antigravity", "_fly")];

/// Modules that the one around them takes something from here, and that Python only reads when a program or
/// one of these others imports them.
const READ_LATER: [(&str, &[&str]); 3] = [
    ("dbm.dumb", &[]),
    (
        "email.charset",
        &["email.feedparser", "email.header", "email.message", "email.mime.", "email.parser", "email.policy"],
    ),
    ("xml.sax.expatreader", &[]),
];

/// Modules of the library with some names that only mean something to the parser.
const PARTLY: [&str; 6] = ["collections", "collections.abc", "contextlib", "copy", "dataclasses", "functools"];

/// What a program can do instead of using a name that isn't supported yet, or a parameter.
const INSTEAD: &[(&str, &str)] = &[
    ("argparse.Action", "`type=` takes any function, and what the parser gives can be changed afterwards"),
    ("logging.handlers.QueueListener", "there is only one thread, and `logger.handle(queue.get())` does the same"),
    ("os.execle", "`os.execve(file, [...], variables)` does the same"),
    ("os.execlpe", "`os.execvpe(file, [...], variables)` does the same"),
    ("os.spawnle", "`os.spawnve(mode, file, [...], variables)` does the same"),
    ("os.spawnlpe", "`os.spawnvpe(mode, file, [...], variables)` does the same"),
    ("shutil.ExecError", "nothing in `shutil` raises it, and Python 3.16 leaves it out"),
    ("shutil.register_archive_format", "a function of your own can make the archive without `shutil`"),
    ("shutil.rmtree(onerror)", "Python calls it old, and `onexc=` gets the error itself"),
    ("sys.executable", "a compiled program runs without Python, and `shutil.which(\"python3\")` finds one"),
    ("sys.modules", "all imports are known before the program starts, so nothing can be added or taken out"),
    (
        "sys.path",
        "`sys.path.insert(0, folder)` works above the `import` if texts, `__file__`, `os.path` and `Path` make the folder",
    ),
    ("sys.settrace", "`typhon why` says what each line costs, and `logging` shows what a program does"),
    ("types.FunctionType", "`callable(value)` says whether something can be called"),
    ("types.LambdaType", "`callable(value)` says whether something can be called"),
    ("types.MethodType", "a function inside of a method can use `self`, and an attribute can hold that function"),
    ("types.ModuleType", "an object of a class of your own can stand for a module"),
    ("warnings.filters", "`warnings.catch_warnings()` brings the filters back at the end of its block"),
];

/// The help for a name that isn't supported yet, as in `os.execle` or `shutil.rmtree(onerror)`.
pub fn instead(name: &str) -> Option<&'static str> {
    INSTEAD.iter().find(|(later, _)| *later == name).map(|&(_, instead)| instead)
}

/// What the names in one file stand for.
#[derive(Default)]
pub(super) struct Names {
    progress: Progress,
    /// Those that aren't simply themselves.
    pub known: HashMap<Sym, Sym>,
    /// What others can import from here, by what it stands for.
    given: HashMap<Sym, Given>,
    /// Those that a `del` took away again.
    gone: Vec<Sym>,
    /// Imported files.
    pub modules: HashMap<Sym, usize>,
    /// Parameters and variables of this function with the names of imported files.
    pub hidden: Vec<Sym>,
    /// Modules like `typing` that only mean something to the parser, by the names they have here.
    pub known_modules: Vec<(Sym, &'static str)>,
    /// What `typing.Callable` and the like became.
    known_parts: Vec<((&'static str, Sym), Sym)>,
    /// Imported names that only mean something to the parser.
    pub helpers: Vec<(Sym, Helper)>,
    /// Where it sets names that could be ones for types. Nobody looks before a type mentions
    /// something that isn't there yet.
    pub later: Option<HashMap<Sym, u32>>,
    /// Where `map` and `filter` are something else than Python's own.
    pub other_maps: Vec<(Sym, Vec<Span>)>,
}

impl Names {
    /// Whether anybody has started to read this file.
    pub fn is_read(&self) -> bool {
        self.progress != Progress::NotYet
    }

    /// Notes that nothing more follows in this file.
    pub fn finish(&mut self) {
        self.progress = Progress::Done;
    }
}

/// What a file defines.
#[derive(Clone, Copy, PartialEq)]
enum Given {
    /// A function or a class, which is the same wherever it is imported.
    Fixed,
    /// `from module import name` copies the value it has right then.
    Variable,
}

/// How far a file was read.
#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum Progress {
    #[default]
    NotYet,
    /// It is being read, or waits for something that it imports.
    Partly,
    Done,
}

impl Names {
    /// What an import made of a name.
    pub fn stands_for(&self, name: Sym) -> Option<Bound> {
        let module = self.modules.get(&name).map(|&file| Bound::Module(file));
        let known = || self.known_modules.iter().find(|known| known.0 == name).map(|known| Bound::Known(known.1));
        let helper = || self.helpers.iter().find(|helper| helper.0 == name).map(|helper| Bound::Helper(helper.1));
        module.or_else(known).or_else(helper).or_else(|| self.known.get(&name).map(|&own| Bound::Same(own)))
    }
}

impl<'a> Parser<'a> {
    pub(super) fn here(&mut self) -> &mut Names {
        &mut self.files[self.file]
    }

    /// What a name stands for at this point.
    pub(super) fn meaning(&mut self, name: Sym) -> Sym {
        if self.sees_scope
            && let Some(own) = self.name_in_scope(name)
        {
            return own;
        }
        if let Some((_, inner)) = self.renamed.iter().rev().find(|(outer, _)| *outer == name) {
            return *inner;
        }
        if let (false, Some(Helper::Waits(kind))) = (self.in_type, self.helper(name)) {
            return self.waiting_class(kind);
        }
        if self.file <= Source::PRELUDE && self.files[self.file].known.is_empty() || self.in_type && name.is_type() {
            return name;
        }
        self.meaning_in(self.file, name)
    }

    /// What a name stands for in a file outside of any function, even if that comes later.
    pub(super) fn meaning_in(&mut self, file: usize, name: Sym) -> Sym {
        match self.files[file].known.get(&name) {
            Some(&own) => own,
            None if let (false, Some(Helper::Waits(kind))) = (self.in_type, self.helper_in(file, name)) => {
                self.waiting_class(kind)
            }
            None if file <= Source::PRELUDE || name.is_shared() => name,
            // Only the parser knows what this is, by the name that it has here.
            None if self.helper_in(file, name).is_some() => name,
            None => {
                let own = match self.tree.symbols.name(name) {
                    "_from_iterable" => self.tree.symbols.fresh("chain.from_iterable"),
                    "_dict_fromkeys" => self.tree.symbols.fresh("fromkeys"),
                    "_ellipsis" => self.tree.symbols.fresh("ellipsis"),
                    "_attributes" => self.tree.symbols.fresh("dict"),
                    "_HeldClass" => self.tree.symbols.fresh("type"),
                    "_code_object" => self.tree.symbols.fresh("code"),
                    "_Ellipsis" => self.tree.symbols.fresh("Ellipsis"),
                    "_dict_keys" => self.tree.symbols.fresh("dict_keys"),
                    "_dict_values" => self.tree.symbols.fresh("dict_values"),
                    "_dict_items" => self.tree.symbols.fresh("dict_items"),
                    "_zip_rows" | "_unzip" | "_unzip_lists" => self.tree.symbols.fresh("zip"),
                    "_Iterator" => self.tree.symbols.fresh("Iterator"),
                    text if text.starts_with('_')
                        && ["builtins.abstract", "builtins.protocols"]
                            .iter()
                            .any(|module| self.source.module(module) == Some(file)) =>
                    {
                        self.tree.symbols.fresh(&text[1..])
                    }
                    text if let Some(shown) = library::shown(self.source, file, text) => self.tree.symbols.fresh(shown),
                    text if let Some(own) = waiting::own_name(text) => self.tree.symbols.fresh(own),
                    text if file == Source::ENUMS => self.tree.symbols.fresh(text.trim_start_matches('_')),
                    "_gather_apart" => self.tree.symbols.fresh("gather"),
                    "_format_of_three" => self.tree.symbols.fresh("format_exception"),
                    "_print_of_three" => self.tree.symbols.fresh("print_exception"),
                    "_iter" => self.tree.symbols.fresh("iter"),
                    "_reversed" => self.tree.symbols.fresh("reversed"),
                    "_range" => self.tree.symbols.fresh("range"),
                    text if let Some(packed) = self.source.packed().iter().find(|packed| packed.name == text) => {
                        self.tree.symbols.fresh(packed.function)
                    }
                    // What a module puts in the place of a method.
                    text if let Some((of, method)) = text.strip_suffix("_own").and_then(library::method) => {
                        let own = self.tree.symbols.fresh(method);
                        self.tree.methods.insert(0, (of, own));
                        own
                    }
                    text if let Some((of, method)) = library::method(text).filter(|_| file == Source::BYTES) => {
                        let own = self.tree.symbols.fresh(method);
                        self.tree.methods.push((of, own));
                        own
                    }
                    text => self.tree.symbols.fresh(text),
                };
                self.files[file].known.insert(name, own);
                own
            }
        }
    }

    /// Notes that the file has this name for others, if it isn't inside of anything.
    pub(super) fn give(&mut self, name: Name) -> Result<()> {
        if name.sym.is_shared() && self.is_outside() {
            return self.need_own(name);
        }
        self.offer(name.sym, Given::Variable);
        Ok(())
    }

    fn offer(&mut self, name: Sym, what: Given) {
        // Only the code in texts imports from the main file.
        let is_import = self.file > Source::PRELUDE || self.source.timed_file().is_some();
        if is_import && self.is_outside() && !self.goes_over {
            self.here().given.insert(name, what);
            self.here().gone.retain(|&gone| gone != name);
        }
    }

    /// Notes that `del` takes a name away. `from module import *` leaves it out then.
    pub(super) fn take_away(&mut self, name: Sym) {
        if self.is_outside() && self.depth == 0 {
            self.here().gone.push(name);
        }
    }

    pub(super) fn is_outside(&self) -> bool {
        !self.in_function && self.class.is_none()
    }

    /// Starts again, now that this file is known to have something of its own under a name
    /// that means something else everywhere else.
    #[cold]
    pub(super) fn need_own(&mut self, name: Name) -> Result<()> {
        let rest = self.source.text_after(name.at);
        let written = rest.split(|c: char| c != '_' && !c.is_alphanumeric()).next().unwrap_or_default();
        let original = self.tree.name(name);
        if written != original {
            // An import gave it this name, which it keeps if the file has something else under the original.
            let what = format!("a new meaning for `{written}`, which is `{original}`, is");
            let problem = Diagnostic::unsupported(&what, Span::new(name.at, name.at + written.len() as u32));
            return Err(Box::new(problem.help("give it another name")));
        }
        self.needs = Some(Need::Own(self.file, name.sym));
        fail("this file has a name of its own for this", self.span(), "")
    }

    /// From here on, this name means what the file has under it.
    pub(super) fn own(&mut self, file: usize, name: Sym) -> Sym {
        let own = self.tree.symbols.fresh(self.tree.symbols.name(name));
        self.files[file].known.insert(name, own);
        own
    }

    /// A new variable takes the name from an imported file.
    pub(super) fn hide_module(&mut self, name: Sym) {
        let is_inside = self.in_function || self.class.is_some();
        let leads_to_nested = self.leads_to_nested(name);
        let names = &mut self.files[self.file];
        let is_operator = |helper: &(Sym, Helper)| matches!(helper, (known, Helper::Operator(..)) if *known == name);
        if names.modules.contains_key(&name)
            || names.known_modules.iter().any(|known| known.0 == name)
            || names.helpers.iter().any(is_operator)
            || leads_to_nested
        {
            if is_inside {
                names.hidden.push(name);
            } else {
                names.modules.remove(&name);
                names.known_modules.retain(|known| known.0 != name);
                names.helpers.retain(|helper| !is_operator(helper));
            }
        }
    }

    /// The module that a name stands for, if it only means something to the parser.
    fn known_module(&self, name: Token) -> Option<&'static str> {
        let names = &self.files[self.file];
        let known = names.known_modules.iter().find(|known| known.0 == name.sym && name.kind == Kind::Name)?;
        (!names.hidden.contains(&name.sym)).then_some(known.1)
    }

    /// Makes one name of `typing.Callable`, as if it were imported by itself.
    pub(super) fn join_known(&mut self) {
        if !self.has_known || self.is(Kind::Dot) {
            return;
        }
        let name_of = |&file: &usize| &*self.source.files()[file].module;
        let whole = self.files[self.file].modules.get(&self.ahead.sym).map(name_of);
        let mut rest = self.source.text_after(self.ahead.hi);
        // `collections.abc.Mapping`
        let inner = rest.strip_prefix(".abc").filter(|rest| whole == Some("collections") && rest.starts_with('.'));
        let partly = || PARTLY.into_iter().find(|&module| whole == Some(module));
        let module = match inner {
            Some(_) => Some("collections.abc"),
            None => self.known_module(self.ahead).or_else(partly),
        };
        let Some(module) = module else { return };
        rest = inner.unwrap_or(rest);
        let Some(rest) = rest.strip_prefix('.') else { return };
        let is_part = |c: char| c == '_' || c.is_alphanumeric();
        let name = &rest[..rest.find(|c| !is_part(c)).unwrap_or(0)];
        if module == "builtins" {
            let sym = self.tree.symbols.known(name);
            if !self.files[self.file].hidden.contains(&sym)
                && let Some(sym) = self.built_in(sym)
            {
                self.lexer.next(&mut self.tree.symbols);
                let part = self.lexer.next(&mut self.tree.symbols);
                self.ahead = Token { sym, ..part };
            }
            return;
        }
        let Some(meaning) = helper(module, name) else { return };
        for _ in 0..if inner.is_some() { 3 } else { 1 } {
            self.lexer.next(&mut self.tree.symbols);
        }
        let part = self.lexer.next(&mut self.tree.symbols);
        let whole = (module, part.sym);
        let known = self.here().known_parts.iter().find(|known| known.0 == whole).map(|known| known.1);
        let found = if let Helper::Elsewhere(module, name) = meaning {
            let file = self.source.module(module).unwrap_or(Source::FUNCTIONS);
            Some(self.of_library(file, name))
        } else {
            known
        };
        let sym = found.unwrap_or_else(|| {
            let sym = self.tree.symbols.fresh(self.tree.symbols.name(part.sym));
            self.here().known_parts.push((whole, sym));
            self.here().helpers.push((sym, meaning));
            sym
        });
        self.ahead = Token { sym, hi: part.hi, ..self.ahead };
    }

    /// What Python has everywhere, even where this file has something else under the same name.
    fn built_in(&mut self, name: Sym) -> Option<Sym> {
        let text = self.tree.symbols.name(name);
        if matches!(text, "filter" | "map") {
            // The parser goes by the text.
            return Some(self.tree.symbols.fresh(text));
        }
        if !name.is_shared() {
            let file =
                [Source::FUNCTIONS, Source::VALUES].into_iter().find(|&file| self.given_by(file, name).is_some());
            return file.map(|file| self.meaning_in(file, name));
        }
        if self.files[self.file].known.get(&name).is_none_or(|&own| own == name) {
            return Some(name);
        }
        let sym = self.tree.symbols.fresh(self.tree.symbols.name(name));
        self.here().known.insert(sym, name);
        Some(sym)
    }

    /// Reads what a program can also find in the module `builtins`.
    fn read_built_in(&mut self) -> Result<()> {
        self.library_file(Source::FUNCTIONS)?;
        self.library_file(Source::VALUES)
    }

    /// The name of a new function or class outside of any other.
    pub(super) fn define(&mut self, name: Name) -> Result<Name> {
        let mut sym = self.meaning(name.sym);
        // These files say what Python has everywhere.
        if sym.is_shared() && !matches!(self.file, Source::PRELUDE..=Source::BYTES) {
            if !self.in_library {
                self.need_own(Name { sym, ..name })?;
            }
            sym = self.own(self.file, sym);
        }
        self.offer(sym, Given::Fixed);
        Ok(Name { sym, ..name })
    }

    /// Goes on from the name of an imported file or a class to what is meant in it.
    pub(super) fn of_module(&mut self, name: Token) -> Result<Token> {
        let found = self.in_module(name)?;
        Ok(self.of_class(found, found.hi == name.hi))
    }

    fn in_module(&mut self, name: Token) -> Result<Token> {
        if self.has_known
            && self.is(Kind::Dot)
            && let Some(module) = self.known_module(name)
        {
            self.advance();
            let part = self.name("a name in the module")?;
            let what = format!("`{}` of `{module}` is", self.tree.name(part));
            return Err(self.later(&what, module, part));
        }
        let mut found = name;
        while self.is(Kind::Dot)
            && let Some(&file) = self.files[self.file].modules.get(&found.sym)
            && !self.files[self.file].hidden.contains(&found.sym)
        {
            self.advance();
            let part = self.name("a name in the module")?;
            if self.source.knows_folder(part.at) {
                let folders = self.tree.symbols.known("_folders");
                return Ok(Token { sym: self.meaning_in(file, folders), hi: self.last, ..name });
            }
            let text = self.tree.name(part);
            let other = self.redirected(file, part.sym).or_else(|| self.replaced(file, part.sym));
            if let Some(sym) = if other.is_none() { self.raw_file(file, part.sym)? } else { other } {
                return Ok(Token { sym, hi: self.last, ..name });
            }
            if let Some((sym, _)) = self.given_by(file, part.sym) {
                return Ok(Token { sym, hi: self.last, ..name });
            }
            let whole = format!("{}.{text}", self.source.files()[file].module);
            let inner = self.source.module(&whole).filter(|_| self.is_read(&whole));
            // `os` always has `os.path`, but it is only read if something in it is needed.
            let has = |file| self.source.text_of(file).contains(&format!("from {whole} import "));
            if let Some(inner) = inner.filter(|_| Source::is_library(file) && has(file)) {
                self.library_file(inner)?;
            }
            let Some(inner) = inner.filter(|&inner| self.files[inner].progress != Progress::NotYet) else {
                if (self.in_function || self.in_type) && self.files[file].progress != Progress::Done {
                    // By the time that this is used, the file will have it.
                    return Ok(Token { sym: self.meaning_in(file, part.sym), hi: self.last, ..name });
                }
                return Err(self.not_in(file, part));
            };
            // Python finds `a.b` as an attribute of `a`.
            let sym = self.tree.symbols.fresh(text);
            self.here().modules.insert(sym, inner);
            found = Token { sym, ..found };
        }
        Ok(found)
    }

    /// `__import__("doctest")` is another way to write an import. What comes back is a name for the
    /// module that nothing else has.
    pub(super) fn imported_here(&mut self, name: Token) -> Result<Token> {
        let is_text = self.ahead.kind == Kind::Str && self.tree.symbols.name(name.sym) == "__import__";
        if !is_text || !self.source.text_after(self.ahead.hi).starts_with(").") {
            return Ok(name);
        }
        self.advance();
        let text = self.advance();
        self.expect(Kind::CloseParen)?;
        let path = self.lexer.text_value(text)?;
        let first = path.split('.').next().unwrap_or(&path);
        self.module(&path, Span::new(text.lo, text.hi), name.lo)?;
        let file = self.source.module(first).expect("it was read before what is in it");
        let sym = self.tree.symbols.fresh(&self.source.files()[file].module);
        self.here().modules.insert(sym, file);
        Ok(Token { sym, ..name })
    }

    /// Whether a name stands for what a module of the library has under this one.
    pub(super) fn is_from(&mut self, sym: Sym, module: &str, name: &'static str) -> bool {
        let name = self.tree.symbols.known(name);
        self.source.module(module).is_some_and(|file| self.files[file].known.get(&name) == Some(&sym))
    }

    /// `chain.from_iterable` is a function of its own.
    pub(super) fn of_function(&mut self, sym: Sym) -> Sym {
        if self.is(Kind::Dot)
            && self.tree.symbols.name(self.ahead.sym) == "from_iterable"
            && self.is_from(sym, "itertools", "chain")
            && let Some(file) = self.source.module("itertools")
        {
            self.advance();
            self.advance();
            let own = self.tree.symbols.known("_from_iterable");
            return self.meaning_in(file, own);
        }
        sym
    }

    /// What a file has under a name, as far as it was read.
    fn given_by(&self, file: usize, name: Sym) -> Option<(Sym, Given)> {
        let names = &self.files[file];
        let own = names.known.get(&name).copied().or((file == Source::MAIN || name.is_shared()).then_some(name))?;
        if !Source::is_library(self.file) && self.source.is_later(file, self.tree.symbols.name(name)) {
            // The library has it for itself.
            return None;
        }
        names.given.get(&own).map(|&given| (own, given))
    }

    /// Says that a name of a module isn't there yet, and what does the same.
    #[cold]
    fn later(&self, what: &str, module: &str, name: Name) -> Box<Diagnostic> {
        let problem = Diagnostic::unsupported(what, self.tree.name_span(name));
        let whole = format!("{module}.{}", self.tree.name(name));
        Box::new(match instead(&whole) {
            Some(instead) => problem.help(instead),
            None => problem,
        })
    }

    /// Whether Python only has this name of a file, or all of the file, on another system.
    fn is_of_other_system(&self, file: usize, name: &str) -> bool {
        Source::is_library(file) && self.source.of_other_system(file).any(|other| other == name)
    }

    #[cold]
    fn not_in(&self, file: usize, name: Name) -> Box<Diagnostic> {
        let text = self.tree.name(name);
        let module = if file == Source::MAIN { MAIN } else { self.source.shown_module(file) };
        let span = self.tree.name_span(name);
        let names = &self.files[file];
        if names.progress != Progress::Done {
            let title = format!("`{module}` has no `{text}` yet, because it is still being read");
            let mut problem = Diagnostic::new("E0303", title, span, "");
            problem.notes.push("these files import each other, so one of them starts without the other".into());
            let fix = "move what both need into a file of its own, or import it under `if TYPE_CHECKING:`";
            return Box::new(problem.help(format!("{fix} if only types need it")));
        }
        const OF_ALL: [&str; 7] =
            ["__builtins__", "__class__", "__dict__", "__loader__", "__package__", "__path__", "__spec__"];
        let problem = Diagnostic::new("E0303", format!("the module `{module}` has no `{text}`"), span, "");
        let is_later = self.source.is_later(file, text);
        if self.is_of_other_system(file, text) || !is_later && self.source.is_elsewhere(file, text) {
            return Box::new(only_elsewhere(problem));
        }
        if is_later || OF_ALL.contains(&text) || Detail::in_text(text).is_some() {
            return self.later(&format!("`{module}.{text}` is"), module, name);
        }
        let whole = format!("{module}.{text}");
        if !self.is_read(&whole) {
            return Box::new(problem.help(format!("Python only has it after `import {whole}`")));
        }
        // Of the library, only what somebody mentions is here.
        let known = if Source::is_library(file) { library::names(self.source, file) } else { vec![] };
        let all = names.given.keys().map(|&sym| self.tree.symbols.name(sym)).chain(known);
        Box::new(match typhon_base::closest(text, all) {
            Some(near) => problem.fix(format!("did you mean `{near}`?"), vec![(span, near.to_string())]),
            None => problem,
        })
    }

    pub(super) fn import(&mut self) -> Result<()> {
        let word = self.advance();
        let start = Span::new(word.lo, word.hi);
        if self.class.is_some() && !self.in_function {
            return unsupported("an import inside a class is", start);
        }
        if word.kind == Kind::Import {
            loop {
                self.import_whole(word.lo)?;
                if !self.eat(Kind::Comma) {
                    return Ok(());
                }
            }
        }
        // `from . import name` starts at the folder of this file.
        let mut dots = 0;
        while matches!(self.tok.kind, Kind::Dot | Kind::Ellipsis) {
            dots += if self.advance().kind == Kind::Dot { 1 } else { 3 };
        }
        let lo = self.tok.lo;
        let place = if self.is(Kind::Import) { None } else { Some(self.name("a module")?) };
        let mut path = place.map_or(String::new(), |place| self.tree.name(place).to_string());
        while place.is_some() && self.eat(Kind::Dot) {
            let part = self.name("a module")?;
            path = format!("{path}.{}", self.tree.name(part));
        }
        let span = Span::new(if place.is_some() { lo } else { start.hi }, self.last);
        self.expect(Kind::Import)?;
        // The parser does all that these are for.
        let is_known =
            dots == 0 && (KNOWN.contains(&&path[..]) || matches!(&path[..], "__future__" | "collections.abc"));
        if !is_known {
            let around = &self.source.files()[self.file];
            path = match around.resolve(dots, &path) {
                Some(path) => path,
                None => return fail("this file isn't in a folder that is a package", span, ""),
            };
        }
        let after = (!is_known).then(|| self.module(&path, span, word.lo)).transpose()?;
        if self.is(Kind::Star) {
            let star = self.advance();
            if !self.is_outside() {
                let (title, span) = ("`import *` is inside of other code", Span::new(star.lo, star.hi));
                let problem = Diagnostic::new("E0102", title, span, "");
                return Err(Box::new(problem.help("Python only allows it outside of all functions and classes")));
            }
            return match after {
                Some(file) => self.import_all(file, star.lo),
                None => unsupported(&format!("importing everything from `{path}` is"), Span::new(star.lo, star.hi)),
            };
        }
        let bracket = self.eat(Kind::OpenParen);
        loop {
            let id = self.open();
            let name = self.name("a name to import")?;
            let known_as = if self.eat(Kind::As) { self.name("a name")? } else { name };
            match after {
                Some(file) if helper(&path, self.tree.name(name)).is_none() => {
                    self.import_from(id, file, name, known_as, word.lo)?;
                }
                _ => self.import_known(id, &path, name, known_as)?,
            }
            if !self.eat(Kind::Comma) || bracket && self.is(Kind::CloseParen) {
                break;
            }
        }
        if bracket {
            self.expect(Kind::CloseParen)?;
        }
        Ok(())
    }

    /// `import a.b as c`
    fn import_whole(&mut self, lo: u32) -> Result<()> {
        let place = self.name("a module")?;
        let first = self.tree.name(place);
        let mut path = first.to_string();
        while self.eat(Kind::Dot) {
            let part = self.name("a module")?;
            path = format!("{path}.{}", self.tree.name(part));
        }
        let span = Span::new(place.at, self.last);
        let known_as = if self.eat(Kind::As) { Some(self.name("a name")?) } else { None };
        if let Some(module) = KNOWN.into_iter().find(|&module| module == path) {
            self.has_known = true;
            let name = known_as.unwrap_or(place);
            self.read_elsewhere(module)?;
            if module == "builtins" {
                self.read_built_in()?;
            }
            return self.imports_as(name, Bound::Known(module));
        }
        let file = self.module(&path, span, lo)?;
        let file = match known_as {
            _ if file == Source::MAIN => file,
            Some(_) => file,
            None => self.source.module(first).expect("it was read before what is in it"),
        };
        self.imports_partly(&path)?;
        self.imports_as(known_as.unwrap_or(place), Bound::Module(file))
    }

    /// Some names in this module only mean something to the parser.
    fn imports_partly(&mut self, path: &str) -> Result<()> {
        if !PARTLY.contains(&path) {
            return Ok(());
        }
        self.has_known = true;
        self.read_elsewhere(path)
    }

    /// `lazy import name` or `lazy from name import other`: the module runs when somebody uses
    /// it. That makes no difference for those that don't do anything then.
    pub(super) fn lazy_import(&mut self) -> Result<()> {
        let word = self.advance();
        self.lazy = Some(Span::new(word.lo, self.tok.lo));
        let result = self.import();
        self.lazy = None;
        result
    }

    /// Reads the files of the library that have what this one calls `typing.Deque`, for example.
    fn read_elsewhere(&mut self, module: &str) -> Result<()> {
        let text = self.source.text_of(self.file);
        for name in ELSEWHERE {
            let Some(Helper::Elsewhere(module, _)) = helper(module, name) else { continue };
            if text.contains(&format!(".{name}")) {
                self.library_file(self.source.module(module).unwrap_or(Source::FUNCTIONS))?;
            }
        }
        Ok(())
    }

    /// Something from a module that only means something to the parser.
    fn import_known(&mut self, id: StmtId, path: &str, name: Name, known_as: Name) -> Result<()> {
        let imported = self.tree.name(name);
        match helper(path, imported) {
            // The module has this under the same name.
            None if path == "builtins" && self.in_library => self.offer(name.sym, Given::Fixed),
            None if path == "builtins" => {
                self.read_built_in()?;
                let Some(sym) = self.built_in(name.sym) else {
                    let what = format!("importing `{imported}` is");
                    return unsupported(&what, self.tree.name_span(name));
                };
                self.imports_as(known_as, Bound::Same(sym))?;
            }
            Some(Helper::File(_)) if self.files[Source::IO].progress == Progress::NotYet => {
                return self.library_file(Source::IO);
            }
            Some(Helper::Elsewhere(module, name)) => {
                let file = self.source.module(module).unwrap_or(Source::FUNCTIONS);
                self.library_file(file)?;
                if name == "SupportsComplex" {
                    self.library_file(Source::VALUES)?;
                }
                let sym = self.of_library(file, name);
                self.imports_as(known_as, Bound::Same(sym))?;
            }
            Some(_) if imported == "StrPath" && !Source::is_library(self.file) => {
                return unsupported("`StrPath` is", self.tree.name_span(name));
            }
            Some(helper) => self.imports_as(known_as, Bound::Helper(helper))?,
            None => return Err(self.later(&format!("importing `{imported}` is"), path, name)),
        }
        self.close(id, StmtKind::Pass);
        Ok(())
    }

    /// Something from a file that was read. `id` is an open statement.
    fn import_from(&mut self, id: StmtId, file: usize, name: Name, known_as: Name, lo: u32) -> Result<()> {
        if self.only_types {
            // It says nothing about when that file runs.
            let sym = self.meaning_in(file, name.sym);
            self.close(id, StmtKind::Pass);
            return self.imports_as(known_as, Bound::Same(sym));
        }
        let raw = self.raw_file(file, name.sym)?.map(|sym| (sym, Given::Fixed));
        match raw.or_else(|| self.given_by(file, name.sym)) {
            Some((sym, Given::Fixed)) => {
                self.imports_as(known_as, Bound::Same(sym))?;
                if self.depth == 0 {
                    self.offer(sym, Given::Fixed);
                }
                self.close(id, StmtKind::Pass);
            }
            // A sentinel is its own type, so it has to stay the same variable.
            Some((sym, Given::Variable))
                if Source::is_library(file) && (self.alias(sym).is_some() || self.placeholder == Some(sym))
                    || self.sentinel_type(sym) != sym =>
            {
                self.imports_as(known_as, Bound::Same(sym))?;
                self.close(id, StmtKind::Pass);
            }
            Some((sym, Given::Variable)) => {
                let value = self.add(Expr::Name(sym), name.at);
                let target = Name { sym: self.meaning(known_as.sym), ..known_as };
                self.give(target)?;
                self.close(id, StmtKind::Assign { target, value });
            }
            None => {
                let path = format!("{}.{}", self.source.files()[file].module, self.tree.name(name));
                if self.source.module(&path).is_none() {
                    if self.in_function && self.files[file].progress == Progress::Partly {
                        // By the time that somebody calls this, the file will have it.
                        let sym = self.meaning_in(file, name.sym);
                        self.awaited.push((file, sym, name));
                        self.close(id, StmtKind::Pass);
                        return self.imports_as(known_as, Bound::Same(sym));
                    }
                    return Err(self.not_in(file, name));
                }
                self.close(id, StmtKind::Pass);
                let inner = self.module(&path, self.tree.name_span(name), lo)?;
                self.imports_partly(&path)?;
                self.imports_as(known_as, Bound::Module(inner))?;
            }
        }
        Ok(())
    }

    /// `from module import *`: everything that doesn't start with `_`.
    fn import_all(&mut self, file: usize, at: u32) -> Result<()> {
        let names = &self.files[file];
        let mut all: Vec<(Sym, Sym)> = names.known.iter().map(|(&name, &own)| (own, name)).collect();
        let is_there = |own: &Sym| names.given.contains_key(own) && !names.gone.contains(own);
        all.retain(|(own, name)| is_there(own) && !self.tree.symbols.name(*name).starts_with('_'));
        all.sort_by_key(|(own, _)| own.0);
        for (_, sym) in all {
            let (id, name) = (self.open(), Name { sym, at });
            self.import_from(id, file, name, name, at)?;
        }
        Ok(())
    }

    /// Reads a file and the packages around it, unless that was done before.
    fn module(&mut self, path: &str, span: Span, lo: u32) -> Result<usize> {
        if self.only_types && path == self.source.main_module() {
            // Python would run it a second time here, but this never runs.
            return Ok(Source::MAIN);
        }
        if self.in_timed && path == MAIN {
            return Ok(Source::MAIN);
        }
        let ends = path.match_indices('.').map(|(at, _)| at).chain([path.len()]);
        let mut file = 0;
        for end in ends {
            // The packages of the library do nothing that its own files need.
            if self.in_library && end < path.len() {
                continue;
            }
            let Some(found) = self.source.module(&path[..end]) else { return Err(missing(&path[..end], path, span)) };
            file = found;
            if file == Source::PRELUDE && !self.in_library {
                return unsupported("importing what is built in is", span);
            }
            if Source::is_library(file) {
                if !self.in_library && self.is_of_other_system(file, &path[..end]) {
                    let title = format!("there is no module `{}`", &path[..end]);
                    return Err(Box::new(only_elsewhere(Diagnostic::new("E0305", title, span, ""))));
                }
                if !self.in_library && self.source.is_later(file, &path[..end]) {
                    return unsupported(&format!("the module `{path}` is"), span);
                }
                if !self.in_library {
                    self.imported.push(file);
                }
                self.library_file(file)?;
                self.run_import(file, span)?;
            } else if self.in_library {
                return self.other_file(file);
            } else if let Some(lazy) = self.lazy {
                let problem = Diagnostic::unsupported("`lazy` for a file of your own is", lazy);
                return Err(Box::new(problem.fix("read it right here", vec![(lazy, String::new())])));
            } else if !self.only_types {
                if self.depth > 0 && self.files[file].progress == Progress::NotYet {
                    self.need_early(file, span)?;
                }
                self.read_once(file, Span::new(lo, span.hi))?;
            }
        }
        Ok(file)
    }

    /// Whether Python has read a module by now, as far as that is up to the program.
    fn is_read(&self, path: &str) -> bool {
        let Some((_, others)) = READ_LATER.iter().find(|(module, _)| *module == path) else { return true };
        let is_it = |module: &str| module == path || others.iter().any(|start| module.starts_with(start));
        self.in_library || self.imported.iter().any(|&file| is_it(&self.source.files()[file].module))
    }

    /// Calls what a module of the library does when somebody imports it.
    fn run_import(&mut self, file: usize, span: Span) -> Result<()> {
        let module = &self.source.files()[file].module;
        let Some(&(_, name)) = AT_IMPORT.iter().find(|(does, _)| does == module) else { return Ok(()) };
        if self.in_library || self.only_types {
            return Ok(());
        }
        if let Some(lazy) = self.lazy {
            return unsupported("`lazy` for a module that does something at once is", lazy);
        }
        let callee = self.of_library(file, name);
        let (id, call) = (self.open(), self.call_with(callee, &[], span.lo));
        self.close(id, StmtKind::Expr(call));
        Ok(())
    }

    /// Something needs a file of the library, but the program has one with the same name. Python
    /// takes that one too, and then something is missing in it.
    fn other_file<T>(&self, file: usize) -> Result<T> {
        let (start, module) = (self.source.range(file).start as u32, self.source.shown_module(file));
        let title = format!("a file called like Python's `{module}`, which something else needs, is");
        let problem = Diagnostic::unsupported(&title, Span::new(start, start));
        Err(Box::new(problem.help("give the file another name")))
    }

    /// Makes sure that a file of the library is there.
    pub(super) fn library_file(&mut self, file: usize) -> Result<()> {
        match self.in_library {
            _ if !Source::is_library(file) => self.other_file(file),
            _ if file == Source::PRELUDE => self.need_prelude(),
            // It stays unread, so that the program can still ask for something in there.
            true if self.needed.get(file).is_none_or(Vec::is_empty) => Ok(()),
            true => self.read_once(file, Span::default()),
            false if self.files[file].progress == Progress::NotYet => self.need(file),
            false => Ok(()),
        }
    }

    /// A class of the library that a program knows by another name.
    pub(super) fn library_class(&mut self, (module, class): (&str, &'a str)) -> Result<Sym> {
        let file = self.source.module(module).expect("it is a part of the library");
        self.library_file(file)?;
        Ok(self.of_library(file, class))
    }

    /// What the library needs for itself is nothing that a program can import.
    pub(super) fn hide_natives(&mut self) {
        for function in self.tree.functions.iter().filter(|function| function.remarks.is_native) {
            self.files[self.source.file_of(function.name.at)].given.remove(&function.name.sym);
        }
        let symbols = &self.tree.symbols;
        for names in &mut self.files[Source::PRELUDE + 1..Source::IMPORTED] {
            names.given.retain(|&sym, _| symbols.name(sym) == "_exit" || !symbols.name(sym).starts_with('_'));
        }
        for file in Source::PRELUDE + 1..Source::IMPORTED {
            for name in self.source.of_other_system(file) {
                let own = self.files[file].known.get(&self.tree.symbols.known(name)).copied();
                own.and_then(|name| self.files[file].given.remove(&name));
            }
        }
    }

    /// `sys.exit` has no code. Whoever calls it raises an exception.
    pub(super) fn name_exit(&mut self) {
        let (file, name) =
            (self.source.module("sys").expect("it is a part of the library"), self.tree.symbols.known("exit"));
        self.files[file].known.insert(name, Sym::SYS_EXIT);
        self.files[file].given.insert(Sym::SYS_EXIT, Given::Fixed);
    }

    /// The class in the library that stands for all kinds of files, with text or with bytes.
    pub(super) fn any_file(&mut self, class: &'static str) -> Sym {
        let name = self.tree.symbols.known(class);
        self.meaning_in(Source::IO, name)
    }

    /// What an attribute is called in the library, where nobody else can mention those that
    /// start with `_`. All files of the library share them.
    pub(super) fn private(&mut self, name: Sym) -> Sym {
        let symbols = &self.tree.symbols;
        let text = symbols.name(name);
        if text == "__replace__" {
            return Sym::REPLACED;
        }
        // What every exception has comes from a file that the runtime knows too. A program can ask
        // for the last ones itself.
        let known = [
            "_args",
            "_cause",
            "_context",
            "_is_quiet",
            "_trace",
            "_arguments",
            "_shown_call",
            "__traceback__",
            "__wrapped__",
        ];
        let is_known = self.file == Source::PRELUDE || known.contains(&text);
        if !text.starts_with('_') || name.has_meaning() || is_known {
            return name;
        }
        let is_shared = |shared: &Sym| symbols.name(*shared).trim_end() == text;
        let is_one = |module: &str| self.source.module(module) == Some(self.file);
        let shares =
            matches!(self.file, Source::FUNCTIONS | Source::BASED) || is_one("asyncio") || is_one("collections");
        // Any class can finish something when nobody needs its objects any more.
        let is_meant = |&shared: &Sym| shares || shared == Sym::GIVE_UP;
        if let Some(shared) = Sym::OF_LIBRARY.into_iter().filter(is_meant).find(is_shared) {
            return shared;
        }
        if let Some(&own) = self.library_names.get(&name) {
            return own;
        }
        let own = self.tree.symbols.fresh(text);
        self.library_names.insert(name, own);
        own
    }

    /// Reads a file at this point, and then goes on here. It does nothing the next time.
    pub(super) fn read_once(&mut self, file: usize, import: Span) -> Result<()> {
        if self.files[file].progress != Progress::NotYet {
            return Ok(());
        }
        self.tree.imported.resize(self.source.files().len(), Span::default());
        self.tree.imported[file] = import;
        self.files[file].progress = Progress::Partly;
        let outer = std::mem::replace(&mut self.file, file);
        let lexer = std::mem::replace(&mut self.lexer, Lexer::new(self.source, file));
        let here = (self.tok, self.ahead, self.last);
        if self.in_library { self.needed_parts() } else { self.program() }?;
        (self.tok, self.ahead, self.last) = here;
        (self.lexer, self.file) = (lexer, outer);
        self.files[file].progress = Progress::Done;
        Ok(())
    }

    /// Whoever imports this file later only gets the names that are there already.
    pub(super) fn no_more_of(&mut self, file: usize) {
        self.files[file].progress = Progress::Done;
    }

    /// `if TYPE_CHECKING:`, which never runs. It imports names for types only, so it doesn't
    /// matter if their file is still being read.
    pub(super) fn imports_for_types(&mut self) -> Result<()> {
        let at = self.advance();
        self.advance();
        self.only_types = true;
        self.block("if")?;
        self.only_types = false;
        if matches!(self.tok.kind, Kind::Else | Kind::Elif) {
            return unsupported("another branch after `if TYPE_CHECKING:` is", self.span());
        }
        self.for_types.get_or_insert(Span::new(at.lo, self.last));
        Ok(())
    }

    /// Fails if a file has names that somebody uses, but was never read.
    pub(super) fn all_read(&self) -> Result<()> {
        for &(file, sym, name) in &self.awaited {
            match self.files[file].given.get(&sym) {
                Some(Given::Fixed) => {}
                Some(Given::Variable) => {
                    let what = format!("importing the variable `{}` before it is set is", self.tree.name(name));
                    let problem = Diagnostic::unsupported(&what, self.tree.name_span(name));
                    return Err(Box::new(problem.help("import its file instead, and write `file.name`")));
                }
                None => return Err(self.not_in(file, name)),
            }
        }
        let is_missing = |names: &Names| names.progress == Progress::NotYet && !names.known.is_empty();
        match (self.for_types, self.files.iter().skip(Source::IMPORTED).any(is_missing)) {
            (Some(span), true) => unsupported("a file that is only imported for its types is", span),
            _ => Ok(()),
        }
    }
}

#[cold]
fn only_elsewhere(mut problem: Diagnostic) -> Diagnostic {
    problem.notes.push("Python only has it on another system".into());
    problem
}

#[cold]
fn missing(part: &str, path: &str, span: Span) -> Box<Diagnostic> {
    let first = part.split('.').next().unwrap_or(part);
    if part == path && typhon_base::is_standard(first) {
        return Box::new(Diagnostic::unsupported(&format!("the module `{path}` is"), span));
    }
    let title = format!("there is no module `{part}`");
    let file = part.replace('.', "/");
    let help = format!("this needs the file `{file}.py` or `{file}/__init__.py` next to the program");
    Box::new(Diagnostic::new("E0305", title, span, "").help(help))
}
