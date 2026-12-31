//! What Python knows about each class and each function: `__name__`, `__qualname__`, `__module__`
//! and `__doc__`.

use crate::tree::{Arg, Class, ClassKind, ExprId, Like, Name, StmtKind, Tree};
use crate::{Expr, Function, Gives, Sym};
use typhon_base::Source;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Detail {
    /// `__name__`
    Name,
    /// `__qualname__`, which also has the classes and functions around it.
    Qualified,
    /// `__module__`
    Module,
    /// `__doc__`
    Doc,
}

/// The answer for one of them.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Fact {
    Text(String),
    Nothing,
    /// Python has an answer, but only its own code says what that is.
    Unknown,
    /// It is an object of some class without such an attribute, which this says.
    Missing(String),
    /// The body of the class sets it like any other attribute.
    Own,
}

impl Detail {
    pub const ALL: [Detail; 4] = [Detail::Name, Detail::Qualified, Detail::Module, Detail::Doc];

    pub fn named(name: Sym) -> Option<Detail> {
        Detail::ALL.into_iter().find(|about| about.sym() == name)
    }

    /// The same for the text of a name.
    pub fn in_text(name: &str) -> Option<Detail> {
        let names = ["__name__", "__qualname__", "__module__", "__doc__"];
        names.iter().position(|&known| known == name).map(|at| Detail::ALL[at])
    }

    /// How a call of [`Builtin::Named`] says which one it means.
    pub(crate) fn as_number(self) -> Expr {
        Expr::Int(self as u64)
    }

    /// What such a call means with these arguments.
    pub fn asked(tree: &Tree, args: &[Arg]) -> Detail {
        match args.get(1).map(|arg| tree[arg.value]) {
            Some(Expr::Int(number)) => Detail::ALL[number as usize],
            _ => Detail::Name,
        }
    }

    /// What reading it from an object of this class gives.
    pub fn missing_in(self, class: &str) -> Fact {
        let name = if self == Detail::Name { "__name__" } else { "__qualname__" };
        Fact::Missing(format!("'{class}' object has no attribute '{name}'"))
    }

    pub fn sym(self) -> Sym {
        match self {
            Detail::Name => Sym::DUNDER_NAME,
            Detail::Qualified => Sym::DUNDER_QUALNAME,
            Detail::Module => Sym::DUNDER_MODULE,
            Detail::Doc => Sym::DUNDER_DOC,
        }
    }
}

/// What Python says about the class of an object that gives its items one by one. It has a class of
/// its own for the iterators of each type.
fn name_of_kept(name: &str) -> Option<Fact> {
    match name {
        "Generator" => Some(Fact::Text("generator".into())),
        "AsyncGenerator" => Some(Fact::Text("async_generator".into())),
        "Coroutine" => Some(Fact::Text("coroutine".into())),
        "Iterator" | "AsyncIterator" => Some(Fact::Unknown),
        _ => None,
    }
}

impl Tree<'_> {
    pub fn about_class(&self, class: &Class, what: Detail) -> Fact {
        let is_library = Source::is_library(class.file as usize);
        let own = self.shared[class.shared.range()].iter().find(|shared| shared.name.sym == what.sym());
        match (what, own.map(|own| self[own.value])) {
            // The module for the system isn't called the same on all of them.
            (Detail::Module, Some(Expr::Str(text)))
                if cfg!(windows) && is_library && &*self.texts[text as usize] == "posix" =>
            {
                Fact::Text("nt".into())
            }
            (Detail::Module | Detail::Doc, Some(Expr::Str(text))) if is_library || !self.is_put(what.sym()) => {
                Fact::Text(self.texts[text as usize].to_string())
            }
            (Detail::Doc, Some(Expr::NoneValue)) if !self.is_put(what.sym()) => Fact::Nothing,
            (Detail::Module | Detail::Doc, Some(_)) => Fact::Own,
            (Detail::Name | Detail::Qualified, _)
                if class.file as usize == Source::FUNCTIONS
                    && let Some(name) = name_of_kept(self.name(class.name)) =>
            {
                name
            }
            _ if is_library && self.is_without_name(class) => Fact::Unknown,
            (Detail::Name, _) => Fact::Text(self.name(class.name).into()),
            (Detail::Qualified, _) => Fact::Text(self.name_of_class(class.name).into_owned()),
            (Detail::Module, _) => Fact::Text(self.module_of(class.file).into()),
            (Detail::Doc, _) => self.doc_of_class(class),
        }
    }

    /// Whether this is a class of the library that Python does in another way.
    fn is_without_name(&self, class: &Class) -> bool {
        const LIKE_PYTHON: [&str; 13] = [
            "_ArgumentGroup",
            "_AsCompletedIterator",
            "_GatheringFuture",
            "_MutuallyExclusiveGroup",
            "_PathParents",
            "_SelectorMapping",
            "_SubParsersAction",
            "_TemporaryFileWrapper",
            "_ZipWriteFile",
            "_grouper",
            "_lru_cache_wrapper",
            "_tee",
            "_wave_params",
        ];
        let name = self.name(class.name);
        name.starts_with('_') && !LIKE_PYTHON.contains(&name)
    }

    /// Whether something gives an attribute with this name another value after its class.
    fn is_put(&self, wanted: Sym) -> bool {
        let is_it = |place: ExprId| matches!(self[place], Expr::Attribute { name, .. } if name == wanted);
        self.stmts.iter().any(|stmt| match stmt.kind {
            StmtKind::Put { place, .. }
            | StmtKind::PutSame { place, .. }
            | StmtKind::PutTyped { place, .. }
            | StmtKind::Change { place, .. }
            | StmtKind::Delete(place) => is_it(place),
            _ => false,
        })
    }

    fn doc_of_class(&self, class: &Class) -> Fact {
        let name = self.name(class.name);
        if let Some(text) = self.written_doc(class.name) {
            return Fact::Text(text);
        }
        if Source::is_library(class.file as usize) {
            let known = DOCS.iter().find(|doc| doc.0 == name && class.file as usize == Source::PRELUDE);
            return known.map_or(Fact::Unknown, |doc| Fact::Text(doc.1.into()));
        }
        match class.like {
            Like::Tuple if class.base.is_none() => {
                let fields: Vec<&str> = self.params[class.fields.range()].iter().map(|f| self.name(f.name)).collect();
                Fact::Text(format!("{name}({})", fields.join(", ")))
            }
            // `@dataclass` makes one of all its attributes.
            Like::Nothing if class.data.is_some() && class.members == 0 => Fact::Unknown,
            _ => Fact::Nothing,
        }
    }

    pub fn about_function(&self, function: u32, what: Detail) -> Fact {
        let code = &self.functions[function as usize];
        let is_python = Source::is_library(code.file as usize);
        match what {
            _ if is_python && code.inner.is_some() => self.about_made(function, what),
            Detail::Name if is_python && code.class.is_none() => self.made_as(code),
            Detail::Name => Fact::Text(self.name(code.name).into()),
            Detail::Doc if is_python => Fact::Unknown,
            Detail::Doc => self.written_doc(code.name).map_or(Fact::Nothing, Fact::Text),
            // Python has many of its functions in other places than the library.
            _ if is_python && !(Source::is_everywhere(code.file as usize) && code.class.is_none()) => Fact::Unknown,
            Detail::Module => Fact::Text(self.module_of(code.file).into()),
            Detail::Qualified => self.qualified_function(function).map_or(Fact::Unknown, Fact::Text),
        }
    }

    /// The name of a function of the library, which Python made some of under another one.
    fn made_as(&self, function: &Function) -> Fact {
        let name = self.name(function.name);
        Fact::Text(match (self.module_of(function.file), name) {
            ("bisect", "bisect" | "insort") => format!("{name}_right"),
            ("calendar", "calendar") => "formatyear".into(),
            ("calendar", "firstweekday") => "getfirstweekday".into(),
            ("calendar", "month" | "week" | "weekheader") => format!("format{name}"),
            ("calendar", "monthcalendar") => "monthdayscalendar".into(),
            ("calendar", "prcal") => "pryear".into(),
            // It depends on the system.
            ("getpass", "getpass") => return Fact::Unknown,
            ("gettext", "Catalog") => "translation".into(),
            ("hashlib", "new") => "__hash_new".into(),
            ("hashlib", _) if name.starts_with("md5") || name.starts_with("sha") => format!("openssl_{name}"),
            ("keyword", "iskeyword" | "issoftkeyword") => "__contains__".into(),
            ("re", "match") => "prefixmatch".into(),
            ("secrets", "randbits") => "getrandbits".into(),
            _ => name.into(),
        })
    }

    /// Python has an object of some class where a function of the library returns another one.
    fn about_made(&self, function: u32, what: Detail) -> Fact {
        match what {
            Detail::Name | Detail::Qualified if self.is_partial(function) => what.missing_in("functools.partial"),
            Detail::Module if self.is_partial(function) => Fact::Text("functools".into()),
            _ => Fact::Unknown,
        }
    }

    /// Whether `functools.partial` made this function.
    pub fn is_partial(&self, function: u32) -> bool {
        let outer = |&function: &u32| self.functions[function as usize].inner.and_then(|inner| inner.outer);
        let first = std::iter::successors(Some(function), outer).last().expect("it starts with one");
        let first = &self.functions[first as usize];
        Source::is_library(first.file as usize) && self.name(first.name) == "partial"
    }

    /// The name of a function with the classes and functions around it.
    fn qualified_function(&self, function: u32) -> Option<String> {
        let code = &self.functions[function as usize];
        let name = self.name(code.name);
        let Some(inner) = code.inner else {
            let class = code.class.map(|class| self.name_of_class(self.classes[class as usize].name));
            return Some(class.map_or(name.into(), |class| format!("{class}.{name}")));
        };
        if inner.is_lambda && self.is_in_generator(code.name) {
            return None;
        }
        if let Some(outer) = inner.outer {
            return Some(format!("{}.<locals>.{name}", self.qualified_function(outer)?));
        }
        let is_around = |class: &&Class| {
            class.kind == ClassKind::Written
                && class.file == code.file
                && (class.start..class.end).contains(&code.exprs.0)
        };
        let class = self.classes.iter().filter(is_around).max_by_key(|class| class.name.at);
        Some(class.map_or(name.into(), |class| format!("{}.{name}", self.name_of_class(class.name))))
    }

    /// Whether a `lambda` stands in `(... for x in xs)`, which is a function of its own for Python.
    fn is_in_generator(&self, lambda: Name) -> bool {
        let is_one = |expr: &Expr| matches!(expr, Expr::Comprehension { gives: Gives::Each(_), .. });
        let mut all = self.exprs.iter().zip(&self.expr_spans);
        all.any(|(expr, span)| is_one(expr) && (span.lo..span.hi).contains(&lambda.at))
    }

    /// The module that a file is, as Python calls it.
    pub fn module_of(&self, file: u32) -> &str {
        match file as usize {
            Source::MAIN => "__main__",
            file if file == Source::PRELUDE || Source::is_everywhere(file) => "builtins",
            file => self.modules[file],
        }
    }

    /// The text at the start of a class or a function.
    fn written_doc(&self, name: Name) -> Option<String> {
        let doc = self.docs.iter().find(|doc| doc.0 == name)?;
        Some(without_margin(&self.texts[doc.1 as usize]))
    }
}

/// What Python makes of the text that describes something: without the spaces that all of its
/// lines have after the first one.
pub(crate) fn without_margin(text: &str) -> String {
    let mut clean = String::with_capacity(text.len());
    let mut column = 0;
    for letter in text.chars() {
        match letter {
            '\t' => {
                let size = 8 - column % 8;
                clean.extend(std::iter::repeat_n(' ', size));
                column += size;
            }
            '\n' | '\r' => {
                clean.push(letter);
                column = 0;
            }
            _ => {
                clean.push(letter);
                column += 1;
            }
        }
    }
    let indent = |line: &str| line.len() - line.trim_start_matches(' ').len();
    let (first, others) = clean.split_once('\n').map_or((&clean[..], None), |(first, others)| (first, Some(others)));
    let mut answer = first.trim_start_matches(' ').to_string();
    let Some(others) = others else { return answer };
    let margin = others.split('\n').filter(|line| !line.trim_matches(' ').is_empty()).map(indent).min().unwrap_or(0);
    for line in others.split('\n') {
        answer.push('\n');
        answer.push_str(&line[indent(line).min(margin)..]);
    }
    answer
}

/// The texts of the exceptions that are built in.
const DOCS: [(&str, &str); 67] = [
    ("ArithmeticError", "Base class for arithmetic errors."),
    ("AssertionError", "Assertion failed."),
    ("AttributeError", "Attribute not found."),
    ("BaseException", "Common base class for all exceptions"),
    ("BlockingIOError", "I/O operation would block."),
    ("BrokenPipeError", "Broken pipe."),
    ("BufferError", "Buffer error."),
    (
        "BytesWarning",
        "Base class for warnings about bytes and buffer related problems, mostly\nrelated to conversion from str \
         or comparing to str.",
    ),
    ("ChildProcessError", "Child process error."),
    ("ConnectionAbortedError", "Connection aborted."),
    ("ConnectionError", "Connection error."),
    ("ConnectionRefusedError", "Connection refused."),
    ("ConnectionResetError", "Connection reset."),
    ("DeprecationWarning", "Base class for warnings about deprecated features."),
    ("EOFError", "Read beyond end of file."),
    ("EncodingWarning", "Base class for warnings about encodings."),
    ("Exception", "Common base class for all non-exit exceptions."),
    ("FileExistsError", "File already exists."),
    ("FileNotFoundError", "File not found."),
    ("FloatingPointError", "Floating-point operation failed."),
    ("FutureWarning", "Base class for warnings about constructs that will change semantically\nin the future."),
    ("GeneratorExit", "Request that a generator exit."),
    ("ImportCycleError", "Import produces a cycle."),
    ("ImportError", "Import can't find module, or can't find name in module."),
    ("ImportWarning", "Base class for warnings about probable mistakes in module imports"),
    ("IndentationError", "Improper indentation."),
    ("IndexError", "Sequence index out of range."),
    ("InterruptedError", "Interrupted by signal."),
    ("IsADirectoryError", "Operation doesn't work on directories."),
    ("KeyError", "Mapping key not found."),
    ("KeyboardInterrupt", "Program interrupted by user."),
    ("LookupError", "Base class for lookup errors."),
    ("MemoryError", "Out of memory."),
    ("ModuleNotFoundError", "Module not found."),
    ("NameError", "Name not found globally."),
    ("NotADirectoryError", "Operation only works on directories."),
    ("NotImplementedError", "Method or function hasn't been implemented yet."),
    ("OSError", "Base class for I/O related errors."),
    ("OverflowError", "Result too large to be represented."),
    ("PendingDeprecationWarning", "Base class for warnings about features which will be deprecated\nin the future."),
    ("PermissionError", "Not enough permissions."),
    ("ProcessLookupError", "Process not found."),
    ("PythonFinalizationError", "Operation blocked during Python finalization."),
    ("RecursionError", "Recursion limit exceeded."),
    ("ReferenceError", "Weak ref proxy used after referent went away."),
    ("ResourceWarning", "Base class for warnings about resource usage."),
    ("RuntimeError", "Unspecified run-time error."),
    ("RuntimeWarning", "Base class for warnings about dubious runtime behavior."),
    ("StopAsyncIteration", "Signal the end from iterator.__anext__()."),
    ("StopIteration", "Signal the end from iterator.__next__()."),
    ("SyntaxError", "Invalid syntax."),
    ("SyntaxWarning", "Base class for warnings about dubious syntax."),
    (
        "SystemError",
        "Internal error in the Python interpreter.\n\nPlease report this to the Python maintainer, along with \
         the traceback,\nthe Python version, and the hardware/OS platform and version.",
    ),
    ("SystemExit", "Request to exit from the interpreter."),
    ("TabError", "Improper mixture of spaces and tabs."),
    ("TimeoutError", "Timeout expired."),
    ("TypeError", "Inappropriate argument type."),
    ("UnboundLocalError", "Local name referenced but not bound to a value."),
    ("UnicodeDecodeError", "Unicode decoding error."),
    ("UnicodeEncodeError", "Unicode encoding error."),
    ("UnicodeError", "Unicode related error."),
    ("UnicodeTranslateError", "Unicode translation error."),
    (
        "UnicodeWarning",
        "Base class for warnings about Unicode related problems, mostly\nrelated to conversion problems.",
    ),
    ("UserWarning", "Base class for warnings generated by user code."),
    ("ValueError", "Inappropriate argument value (of correct type)."),
    ("Warning", "Base class for warning categories."),
    ("ZeroDivisionError", "Second argument to a division or modulo operation was zero."),
];
