//! Follows Python's grammar, with one function per kind of statement and a table of
//! precedences for operators.
//!
//! Python that this version can't compile yet gets its own message, so nobody
//! is told that valid code is a syntax error.

use crate::about::Detail;
use crate::bases::Bases;
use crate::lexer::Lexer;
use crate::token::{Kind, Token};
use crate::tree::*;
use crate::{Builtin, Item, Sym, Symbols, TypeParam};
use classes::{Above, Helper, helper};
pub(crate) use closures::{NO_CLASS, NO_FUNCTION};
use closures::{Of, itself};
use enums::Members;
use managers::{Told, Used};
use modules::Names;
use overloads::Overload;
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;
use typhon_base::{Diagnostic, Source, Span};

mod about;
mod aliases;
mod auto;
mod based;
mod classes;
mod closures;
mod commands;
mod data;
mod dispatched;
mod enum_bases;
mod enum_calls;
mod enum_init;
mod enums;
mod examples;
mod fields;
mod finals;
mod flags;
mod formats;
mod forwards;
mod generics;
mod groups;
mod inner;
mod kept;
mod library;
pub use library::{methods_of_bytes, methods_of_class};
pub use modules::instead;
mod evaluated;
mod managers;
mod mapped;
mod matching;
mod modules;
mod names;
mod nested;
mod nothing;
mod opened;
mod operators;
mod overloads;
mod packed;
mod partials;
mod passed;
mod properties;
mod quiet;
mod recovery;
mod redirected;
mod replaced;
mod sentinels;
mod subclassed;
mod templates;
mod tests;
mod timed;
mod tracebacks;
mod tuples;
mod unhashed;
mod updated;
mod values;
mod waiting;
mod warned;
mod watched;
mod weakly;
mod zipped;

type Result<T> = std::result::Result<T, Box<Diagnostic>>;

/// Python itself gives up at a similar depth.
const MAX_DEPTH: u32 = 200;

/// What an operator between two values does.
#[derive(Clone, Copy)]
enum Infix {
    Binary(BinaryOp),
    Compare(CompareOp),
    /// `not`, which only continues an expression as `not in`.
    NotIn,
    And,
    Or,
    None,
}

// How tightly operators bind, from the loosest.
const OR: u8 = 1;
const AND: u8 = 2;
const NOT: u8 = 3;
const COMPARE: u8 = 4;

/// The precedence and meaning of each token that can follow a value.
static INFIX: [(u8, Infix); Kind::COUNT] = {
    use {BinaryOp as B, CompareOp as C, Infix::*, Kind as K};
    let rows = [
        (K::Or, OR, Or),
        (K::And, AND, And),
        (K::Not, COMPARE, NotIn),
        (K::In, COMPARE, Compare(C::In)),
        (K::Is, COMPARE, Compare(C::Is)),
        (K::EqEq, COMPARE, Compare(C::Eq)),
        (K::NotEq, COMPARE, Compare(C::Ne)),
        (K::Less, COMPARE, Compare(C::Lt)),
        (K::LessEq, COMPARE, Compare(C::Le)),
        (K::Greater, COMPARE, Compare(C::Gt)),
        (K::GreaterEq, COMPARE, Compare(C::Ge)),
        (K::Bar, 5, Binary(B::Or)),
        (K::Caret, 6, Binary(B::Xor)),
        (K::Amp, 7, Binary(B::And)),
        (K::LessLess, 8, Binary(B::Shl)),
        (K::GreaterGreater, 8, Binary(B::Shr)),
        (K::Plus, 9, Binary(B::Add)),
        (K::Minus, 9, Binary(B::Sub)),
        (K::Star, 10, Binary(B::Mul)),
        (K::Slash, 10, Binary(B::Div)),
        (K::SlashSlash, 10, Binary(B::FloorDiv)),
        (K::Percent, 10, Binary(B::Mod)),
        (K::At, 10, Binary(B::MatMul)),
    ];
    let mut table = [(0, None); Kind::COUNT];
    let mut row = 0;
    while row < rows.len() {
        table[rows[row].0 as usize] = (rows[row].1, rows[row].2);
        row += 1;
    }
    table
};

/// Reads a program, or finds all the statements in it that can't be read.
pub fn parse(source: &Source) -> std::result::Result<Tree<'_>, Vec<Diagnostic>> {
    loop {
        let before = source.found();
        match read(source, false) {
            (tree, problems) if problems.is_empty() => return Ok(tree),
            (_, problems) if source.found() == before => return Err(problems),
            // Now it is clear which comprehension has to be a function.
            _ => {}
        }
    }
}

/// Reads a program as far as possible, without the statements that can't be read.
pub fn parse_partly(source: &Source) -> (Tree<'_>, Vec<Diagnostic>) {
    loop {
        let before = source.found();
        let result = read(source, true);
        if source.found() == before {
            return result;
        }
    }
}

fn read(source: &Source, is_partly: bool) -> (Tree<'_>, Vec<Diagnostic>) {
    let start = || Parser { is_partly, ..Parser::new(source) };
    let (mut library, mut own, mut early, mut used) = (source.wanted().to_vec(), vec![], vec![], vec![]);
    let mut set_up = vec![];
    let (mut parser, result) = loop {
        let mut parser = start();
        parser.used.clone_from(&used);
        let ready = if library.is_empty() { Ok(()) } else { parser.library(&library) };
        for &(file, name) in &own {
            parser.own(file, name);
        }
        parser.early.clone_from(&early);
        parser.set_up.clone_from(&set_up);
        let result = ready.and_then(|()| parser.whole_program());
        // Most programs find out soon what else they need of the library, or never.
        match parser.needs.take() {
            Some(Need::Library(file)) => library.push(file),
            Some(Need::Own(file, name)) => own.push((file, name)),
            Some(Need::Early(file)) => early.push(file),
            Some(Need::Used(what)) => used.push(what),
            Some(Need::SetUp(class)) => set_up.push(class),
            None => break (parser, result),
        }
    };
    if let Err(problem) = result {
        // Nothing of the program is there yet, and what there is of the library isn't complete.
        if parser.in_library {
            parser = start();
        }
        parser.note(*problem);
    }
    parser.tree.guards.sort_by_key(|guard| (guard.from.index(), std::cmp::Reverse(guard.to.index())));
    Bases::default().settle(&mut parser.tree);
    (parser.tree, parser.problems)
}

const ALONE: &str = "a `*` needs something next to it, as in `first, *rest`";

/// What a statement sets.
enum Target {
    Name(Name),
    /// An attribute or an item.
    Place(ExprId),
    /// Several at once, each with where it stands.
    Several(Vec<(Target, Span)>),
    /// `*rest`, as one of several.
    Rest(Box<Target>),
}

struct Parser<'a> {
    lexer: Lexer<'a>,
    tok: Token,
    ahead: Token,
    /// Where the token before `tok` ended.
    last: u32,
    depth: u32,
    in_loop: bool,
    in_function: bool,
    /// Whether another function is around that one.
    in_inner: bool,
    /// The function around this point.
    function: Option<u32>,
    /// The one around it.
    around: Option<u32>,
    /// Whether the function around this point had a `yield` so far.
    yields: bool,
    /// What else is special about it.
    waits: waiting::Waits,
    /// Inside of a `finally`, which nothing may leave early.
    no_return: bool,
    /// The same, unless there is a loop in between.
    no_break: bool,
    /// Whether that is an `except*` and not a `finally`.
    in_star: bool,
    has_prelude: bool,
    /// Whether the library is being read, which comes before everything else.
    in_library: bool,
    /// Whether the program can say itself what `object.name` is, so that each call of a method
    /// needs a place for that.
    has_hooks: bool,
    /// Whether some enum can have members that can be called, which needs a place in each call too.
    calls_members: bool,
    /// Whether some object can ask for its name in a class.
    has_set_name: bool,
    /// Whether the program has some names, once somebody has asked.
    mentioned: RefCell<HashMap<String, bool>>,
    /// Whether some object can be a `SimpleNamespace`.
    has_spaces: bool,
    /// A file of the library that has to be there from the start.
    needs: Option<Need>,
    /// The files that functions import.
    early: Vec<quiet::Early>,
    /// Where the statement around this point starts that isn't in any block.
    outermost: u32,
    /// The variables that they copy: for which import, what, and where.
    copied: Vec<(Span, Sym, Span)>,
    /// The last function of the library that isn't inside of anything.
    last_defined: Option<Sym>,
    /// The names of methods for each `@overload` but the first.
    versions: Vec<Vec<(Sym, Sym)>>,
    /// The parts of each file of the library that the program needs, if anybody has looked.
    needed: Vec<Vec<(Span, Vec<Span>)>>,
    /// The files of the library that the program itself imports.
    imported: Vec<usize>,
    /// What every exception has and the program doesn't look at.
    unseen: Vec<Span>,
    /// The names of the exceptions that are handled around this point, and what they stand for.
    renamed: Vec<(Sym, Sym)>,
    /// The parameters `*args: P.args, **kwargs: P.kwargs` of the functions around this point.
    passed: Vec<passed::Passed>,
    /// While the parameters of a function are read, whether one is a `Callable[..., R]`.
    takes_any: Option<bool>,
    /// Methods with decorators, whose class isn't complete yet.
    forwarded: Vec<forwards::Forwarded>,
    /// Variables with the type `Final`.
    finals: Vec<Name>,
    /// What the blocks around this point import.
    bound: Vec<inner::Inner>,
    /// What this function imported in blocks that ended.
    unbound: Vec<inner::Inner>,
    /// What functions import from files that weren't read to their end yet.
    awaited: Vec<(usize, Sym, Name)>,
    /// The names in the `__exit__` around this point.
    told: Option<Told>,
    used: Vec<Used>,
    /// While the examples of docstrings are read.
    shown: Option<Box<examples::Shown>>,
    /// The functions of `struct` that have a format, if the program needs them.
    packers: Vec<Sym>,
    /// The functions `timeit` and `repeat` of the library, if the program needs them.
    timers: Option<[Sym; 3]>,
    /// `warnings.warn`, if the program needs it.
    warner: Option<Sym>,
    /// Where the function that is being read has the place of its caller, if it warns about that.
    caller: Option<warned::Caller>,
    /// Whether the program sets `sys.stdout`.
    sets_output: bool,
    /// The functions of the library that the program replaces.
    replaced: Vec<replaced::Replaced>,
    /// `functools.partial`, if the program needs it, and the variables with what it returned.
    partial: Option<Sym>,
    /// `functools.Placeholder`, which leaves a place open.
    placeholder: Option<Sym>,
    partials: Vec<partials::Partial>,
    /// The functions with a version for each class.
    dispatched: Vec<dispatched::Dispatched>,
    /// Where functions stand in calls of `update_wrapper` that their `def` knows about.
    updated: Vec<u32>,
    /// The type variable that `AnyStr` is: a place in [`Tree::type_vars`].
    any_str: Option<u16>,
    /// The code in texts that they run, by its number in the source, and the name of its function.
    timed: Vec<(usize, Sym)>,
    /// While that code is read.
    in_timed: bool,
    /// The word `lazy` of the import that is being read.
    lazy: Option<Span>,
    /// The class around this point.
    class: Option<u32>,
    class_name: Option<Sym>,
    /// What the bodies of the classes around this point can use, and whether this point can.
    scopes: Vec<nested::Scope>,
    sees_scope: bool,
    /// Where a comprehension says what it goes over. Nobody else sees these names.
    goes_over: bool,
    /// The hidden name of the class inside of another one that is read next.
    inside: Option<Sym>,
    /// `self` or `cls` in the method around this point.
    own_object: Option<nested::OwnObject>,
    /// The function whose `def` ended right before this point.
    last_function: Option<about::LastFunction>,
    /// Each `Name[index]` outside of types, if any class has a `__class_getitem__`.
    class_items: Vec<ExprId>,
    /// What it is based on.
    base: Option<Name>,
    /// Whether it is based on a named tuple.
    in_tuple: bool,
    /// Whether its objects are tests, and all classes with such objects so far.
    in_tests: bool,
    tests: Vec<u32>,
    /// Where the names of the classes are that have a `setUp` for tests, but are none themselves.
    set_up: Vec<u32>,
    /// The classes with methods that the library finds by their names, and who finds them.
    finding: Vec<(u32, usize)>,
    /// The first entry of [`Tree::shared`] that belongs to it.
    first_shared: usize,
    /// Calls of `exit` and `quit`, which do the same as `sys.exit`.
    exits: Vec<(StmtId, ExprId)>,
    by_place: Vec<matching::ByPlace>,
    /// Inside of something that says which type a value has.
    in_type: bool,
    /// Between a name and the body of its function or class.
    in_header: bool,
    /// The type parameters of everything around this point.
    type_params: Vec<TypeParam>,
    /// Those of the enum that is being read, and all that are complete.
    members: Option<Members>,
    /// Whether the class that is being read says `__hash__ = None`.
    unhashed: bool,
    /// Its `__init__`, if it has one.
    init: Option<enum_init::Init>,
    /// Whether that class is a protocol.
    in_protocol: bool,
    /// In a `TypedDict`, whether its keys have to be there.
    total: Option<bool>,
    /// Whether some file imports a whole module that only means something here.
    has_known: bool,
    /// Whether a type is `Any`. Then the library has what can be done with one.
    has_any: bool,
    /// What the checker wants to be objects.
    kept_parts: kept::KeptParts,
    enums: Vec<enums::Enum>,
    /// Those without members, which others can be based on.
    open_enums: Vec<enum_bases::Open<'a>>,
    /// The attributes of data classes that some methods leave out, and whether anything about
    /// one of them isn't as usual.
    options: Vec<(u32, Sym, data::Options)>,
    has_options: bool,
    /// Whether the program asks for the fields of its data classes.
    has_tables: bool,
    /// Each `InitVar` of a data class.
    passed_on: Vec<fields::Passed>,
    aliases: aliases::Aliases,
    /// The names of attributes that only the library can mention.
    library_names: HashMap<Sym, Sym>,
    aliases_as_values: Vec<aliases::AsValue>,
    /// Around the names for types that are being read, from the outermost to the innermost.
    outside: Vec<aliases::Outside>,
    /// The functions that `map` and `filter` call, and where. They look at each name only once.
    kept: Vec<(Sym, Span)>,
    /// The attributes that are read twice for one that the program writes.
    read_twice: Vec<(Sym, Span)>,
    /// Everything that is wrong so far.
    problems: Vec<Diagnostic>,
    /// Whether somebody wants the tree even if there are problems.
    is_partly: bool,
    source: &'a Source,
    /// The one that is being read, of [`Source::files`].
    file: usize,
    files: Vec<Names>,
    /// Inside of `if TYPE_CHECKING:`, and where the first one of these is.
    only_types: bool,
    for_types: Option<Span>,
    tree: Tree<'a>,
    // Lists that aren't complete yet. Inner ones sit on top of outer ones.
    items: Vec<ExprId>,
    args: Vec<Arg>,
    links: Vec<(CompareOp, ExprId)>,
    /// The defaults that inner functions take along, each after its first expression.
    defaults: Vec<ExprId>,
}

/// What has to be known before the program can be read from its start.
#[derive(Clone, Copy)]
enum Need {
    /// It uses this file of the library.
    Library(usize),
    /// A file has something of its own under a name that Python has everywhere.
    Own(usize, Sym),
    /// A function imports this file of the program, at this place.
    Early(quiet::Early),
    Used(Used),
    /// The class with its name at this place has a `setUp` for the tests of another one.
    SetUp(u32),
}

/// How much of the tree there was at some point.
struct Start {
    exprs: usize,
    items: usize,
    args: usize,
    links: usize,
    guards: usize,
    functions: usize,
    stmts: usize,
    named: usize,
}

/// What an f-string shows between two braces.
struct Shown<'a> {
    value: ExprId,
    /// The source of the value.
    expression: &'a str,
    /// The same with the `=` after it, if that is to be shown.
    source: Option<&'a str>,
    how: Conversion,
    format: Option<ExprId>,
    lo: u32,
}

fn append<'a>(text: &mut Cow<'a, str>, more: Cow<'a, str>) {
    match text.is_empty() {
        true => *text = more,
        false => text.to_mut().push_str(&more),
    }
}

/// Moves the entries above `from` to their final place.
fn finish<T: Copy>(from: usize, scratch: &mut Vec<T>, list: &mut Vec<T>) -> List {
    let start = list.len() as u32;
    list.extend_from_slice(&scratch[from..]);
    scratch.truncate(from);
    List { start, len: list.len() as u32 - start }
}

/// What the file with the exceptions has for itself, and what Python calls it.
const PRIVATE: [(&str, &str); 29] = [
    ("_text", "_text"),
    ("_args", "_args"),
    ("_cause", "_cause"),
    ("_context", "_context"),
    ("_is_quiet", "_is_quiet"),
    ("_place", "_place"),
    ("_trace", "_trace"),
    ("_notes", "_notes"),
    ("_calls", "_calls"),
    ("_count", "_count"),
    ("_arguments", "_arguments"),
    ("_shows_later", "_shows_later"),
    ("_make_texts", "_make_texts"),
    ("_shown_call", "_shown_call"),
    ("_values_in", "_values_in"),
    ("_value_at", "_value_at"),
    ("_quoted_at", "_quoted_at"),
    ("RefuseLater", "RefuseLater"),
    ("BytesOf", "BytesOf"),
    ("ErrorPlaces", "ErrorPlaces"),
    ("ErrorPlace", "ErrorPlace"),
    ("ErrorPasses", "ErrorPasses"),
    ("ErrorForgets", "ErrorForgets"),
    ("ErrorNear", "ErrorNear"),
    ("ErrorTrace", "ErrorTrace"),
    ("_calls_at", "_calls_at"),
    ("_code", "code"),
    ("_frame", "frame"),
    ("_traceback", "traceback"),
];

impl<'a> Parser<'a> {
    fn new(source: &'a Source) -> Parser<'a> {
        let size = source.text().len();
        let mut parser = Parser {
            lexer: Lexer::new(source, Source::MAIN),
            tok: Token { kind: Kind::End, sym: Sym(0), lo: 0, hi: 0 },
            ahead: Token { kind: Kind::End, sym: Sym(0), lo: 0, hi: 0 },
            last: 0,
            depth: 0,
            in_loop: false,
            in_function: false,
            in_inner: false,
            function: None,
            around: None,
            yields: false,
            waits: waiting::Waits::default(),
            no_return: false,
            no_break: false,
            in_star: false,
            has_prelude: false,
            in_library: false,
            has_hooks: false,
            calls_members: false,
            has_set_name: false,
            mentioned: RefCell::default(),
            has_spaces: false,
            needs: None,
            early: vec![],
            outermost: 0,
            copied: vec![],
            last_defined: None,
            versions: vec![],
            needed: vec![],
            imported: vec![],
            unseen: vec![],
            renamed: vec![],
            passed: vec![],
            takes_any: None,
            forwarded: vec![],
            finals: vec![],
            bound: vec![],
            unbound: vec![],
            awaited: vec![],
            told: None,
            used: vec![],
            shown: None,
            packers: vec![],
            timers: None,
            warner: None,
            caller: None,
            sets_output: false,
            replaced: vec![],
            partial: None,
            placeholder: None,
            partials: vec![],
            dispatched: vec![],
            updated: vec![],
            any_str: None,
            timed: vec![],
            in_timed: false,
            lazy: None,
            class: None,
            class_name: None,
            scopes: vec![],
            sees_scope: false,
            goes_over: false,
            inside: None,
            own_object: None,
            last_function: None,
            class_items: vec![],
            base: None,
            in_tuple: false,
            in_tests: false,
            tests: vec![],
            set_up: vec![],
            finding: vec![],
            first_shared: 0,
            exits: vec![],
            by_place: vec![],
            in_type: false,
            in_header: false,
            type_params: vec![],
            members: None,
            init: None,
            unhashed: false,
            in_protocol: false,
            total: None,
            has_known: false,
            has_any: source.needs_any(),
            kept_parts: kept::KeptParts { all: source.kept(), ..Default::default() },
            enums: vec![],
            open_enums: vec![],
            options: vec![],
            has_options: false,
            has_tables: false,
            passed_on: vec![],
            aliases: aliases::Aliases::default(),
            aliases_as_values: vec![],
            outside: vec![],
            library_names: Default::default(),
            kept: vec![],
            read_twice: vec![],
            problems: vec![],
            is_partly: false,
            source,
            file: Source::MAIN,
            files: source.files().iter().map(|_| Names::default()).collect(),
            only_types: false,
            for_types: None,
            // Untouched memory is free, so guess high instead of growing.
            tree: Tree {
                symbols: Symbols::new(size / 128),
                prelude: Prelude::default(),
                exprs: Vec::with_capacity(size / 4 + 1),
                expr_spans: Vec::with_capacity(size / 4 + 1),
                stmts: Vec::with_capacity(size / 8 + 1),
                stmt_spans: Vec::with_capacity(size / 8 + 1),
                set_once: OnceLock::new(),
                functions: vec![],
                classes: vec![],
                shared: vec![],
                forwarding: vec![],
                own: vec![],
                untyped: vec![],
                only_there: vec![],
                own_attributes: Default::default(),
                docs: vec![],
                only_data: Default::default(),
                typed_field: None,
                set_names: vec![],
                nested: vec![],
                lines: vec![],
                sentinels: vec![],
                has_literals: false,
                has_kinds: false,
                has_guards: false,
                has_kept: false,
                either: vec![],
                after_type: vec![],
                split: vec![],
                setters: vec![],
                deleters: vec![],
                kept: vec![],
                apart: vec![],
                methods: vec![],
                weak_methods: vec![],
                has_proxies: false,
                same_methods: vec![],
                set_by_init: vec![],
                shown: vec![],
                finders: vec![],
                member_lists: vec![],
                members: vec![],
                taken: vec![],
                modules: source.files().iter().map(|file| &*file.module).collect(),
                imported: vec![],
                more_bases: vec![],
                has_copies: false,
                wrong_bases: vec![],
                abstract_classes: vec![],
                bases: vec![],
                tests: None,
                at_exit: None,
                watcher: None,
                params: vec![],
                args: vec![],
                items: vec![],
                links: vec![],
                guards: vec![],
                named: vec![],
                generics: vec![],
                type_vars: vec![],
                given_types: vec![],
                recursive: vec![],
                texts: vec![],
            },
            items: vec![],
            args: vec![],
            links: vec![],
            defaults: vec![],
        };
        // No id has the number 0, and 1 is the one of `ExprId::PLACEHOLDER`.
        parser.add(Expr::NoneValue, 0);
        parser.add(Expr::NoneValue, 0);
        parser
    }

    fn whole_program(&mut self) -> Result<()> {
        self.program()?;
        self.examples()?;
        self.timed_texts()?;
        self.all_tests()?;
        self.at_exit();
        // Of the functions without an import, only those that the library has aren't there yet.
        let mut is_used = |name| self.tree.symbols.len() as u32 > self.tree.symbols.known(name).0;
        if self.needed.is_empty() && library::names(self.source, Source::FUNCTIONS).into_iter().any(&mut is_used) {
            return self.need(Source::FUNCTIONS);
        }
        if self.needed.is_empty() && ["complex", "memoryview", "slice"].into_iter().any(&mut is_used) {
            return self.need(Source::VALUES);
        }
        if self.has_any && !self.files[Source::ANY].is_read() {
            return self.need(Source::ANY);
        }
        if self.source.needs_classes() && !self.files[Source::VALUES].is_read() {
            return self.need(Source::VALUES);
        }
        if !self.problems.is_empty() {
            // `typhon check --fix` still looks at the rest, and other problems may only follow from these.
            _ = self.settle_names().and_then(|()| self.enums());
            self.generics();
            return Ok(());
        }
        self.settle_names()?;
        self.class_items();
        self.all_exits()?;
        self.enums()?;
        self.generics();
        self.check_read_twice()?;
        self.check_warner()?;
        self.check_redirects()?;
        let own = (0..self.files.len()).filter(|&file| !Source::is_library(file));
        self.tree.only_there = own.flat_map(|file| self.files[file].helpers.iter().map(|known| known.0)).collect();
        self.check_finals()?;
        self.check_copied()?;
        self.all_read()
    }

    /// Looks at what names are, now that all of them are known.
    fn settle_names(&mut self) -> Result<()> {
        self.throwaways();
        self.aliases_or_locals()?;
        self.aliases_or_variables();
        self.closures()?;
        self.match_args()
    }

    /// Gives every `_` a variable of its own if nothing reads it, so that each one can have
    /// another type: `name, _ = pair` and `for _ in range(3)`.
    fn throwaways(&mut self) {
        let (count, name) = (self.tree.symbols.len(), self.tree.symbols.known("_"));
        let is_read = |expr: &Expr| match *expr {
            Expr::SetName { target, .. } | Expr::Bind { target, .. } => target.sym == name,
            expr => expr.reads() == Some(name),
        };
        let is_shared = |stmt: &Stmt| match stmt.kind {
            StmtKind::Global(other) | StmtKind::Nonlocal(other) | StmtKind::Forget(other) => other.sym == name,
            StmtKind::Declare { target, value: None, .. } => target.sym == name,
            _ => false,
        };
        if name.0 as usize >= count || self.tree.exprs.iter().any(is_read) || self.tree.stmts.iter().any(is_shared) {
            return;
        }
        let (symbols, split) = (&mut self.tree.symbols, &mut self.tree.split);
        for stmt in &mut self.tree.stmts {
            if let StmtKind::Assign { target, .. }
            | StmtKind::For { target, .. }
            | StmtKind::Except { name: Some(target), .. } = &mut stmt.kind
                && target.sym == name
            {
                target.sym = symbols.fresh("_");
                split.push((target.sym, name));
            }
        }
        for expr in &mut self.tree.exprs {
            if let Expr::Each { target, .. } = expr
                && target.sym == name
            {
                target.sym = symbols.fresh("_");
            }
        }
    }

    /// Reads all statements that the lexer has.
    fn program(&mut self) -> Result<()> {
        // A comment about the encoding decides how everything after it is read.
        if let Some(problem) = self.lexer.problem.take() {
            return Err(problem);
        }
        self.find_nested();
        self.refill();
        self.statements()
    }

    /// Reads what the program needs of the library, and is ready for the text again.
    fn library(&mut self, files: &[usize]) -> Result<()> {
        self.in_library = true;
        let mut files = files.to_vec();
        if self.find_needed(&files) {
            // The parser would only see it after everything else, and start over.
            files.push(Source::ANY);
            self.find_needed(&files);
        }
        self.has_prelude = !self.needed[Source::PRELUDE].is_empty() || files.contains(&Source::PRELUDE);
        if self.has_prelude {
            self.exceptions()?;
        }
        self.file = Source::MAIN;
        self.name_exit();
        // The others use `bytes` inside of their functions, where it's too late to read about it.
        for file in std::iter::once(Source::BYTES).chain(Source::PRELUDE + 1..Source::IMPORTED) {
            if files.contains(&file) || !self.needed[file].is_empty() {
                self.read_once(file, Span::default())?;
            }
            if file == Source::BYTES {
                self.read_redirects()?;
            }
        }
        self.hide_natives();
        self.find_packers();
        self.find_timers();
        self.find_warner();
        self.find_partial();
        self.find_watcher();
        self.in_library = false;
        self.tree.prelude = Prelude {
            stmts: self.tree.stmts.len() as u32,
            functions: self.tree.functions.len() as u32,
            classes: self.tree.classes.len() as u32,
            has_exceptions: self.has_prelude,
        };
        (self.lexer, self.last) = (Lexer::new(self.source, Source::MAIN), 0);
        Ok(())
    }

    fn exceptions(&mut self) -> Result<()> {
        // Nobody else can mention what is private there. Python shows some of it by other names.
        for (name, shown) in PRIVATE {
            let first = self.tree.symbols.known(name);
            let own = self.tree.symbols.fresh(shown);
            self.renamed.push((first, own));
        }
        let (start, unseen) = (self.source.range(Source::PRELUDE).start as u32, std::mem::take(&mut self.unseen));
        self.lexer = Lexer::starting_at(self.source, Source::PRELUDE, start, unseen);
        self.file = Source::PRELUDE;
        self.program()?;
        let is_shown = |(first, own): &(Sym, Sym)| self.tree.symbols.name(*first) != self.tree.symbols.name(*own);
        let shown: Vec<_> = self.renamed.drain(..).filter(is_shown).collect();
        self.files[Source::PRELUDE].known.extend(shown);
        self.no_more_of(Source::PRELUDE);
        Ok(())
    }

    /// Stops here and starts again with the exceptions, unless they are there already.
    #[inline]
    fn need_prelude(&mut self) -> Result<()> {
        if self.has_prelude { Ok(()) } else { self.need(Source::PRELUDE) }
    }

    /// The same for any file of the library.
    #[cold]
    fn need(&mut self, file: usize) -> Result<()> {
        self.needs = Some(Need::Library(file));
        fail("this needs a part of the library", self.span(), "")
    }

    #[inline]
    fn is(&self, kind: Kind) -> bool {
        self.tok.kind == kind
    }

    fn span(&self) -> Span {
        Span::new(self.tok.lo, self.tok.hi)
    }

    #[inline]
    fn advance(&mut self) -> Token {
        let token = self.tok;
        self.last = token.hi;
        self.tok = self.ahead;
        self.ahead = self.lexer.next(&mut self.tree.symbols);
        if self.has_known {
            self.join_known();
        }
        token
    }

    /// Starts to read what the lexer has now.
    fn refill(&mut self) {
        self.tok = Token { kind: Kind::Newline, ..self.tok };
        self.ahead = self.lexer.next(&mut self.tree.symbols);
        self.join_known();
        self.tok = self.ahead;
        self.ahead = self.lexer.next(&mut self.tree.symbols);
        self.join_known();
    }

    #[inline]
    fn eat(&mut self, kind: Kind) -> bool {
        let found = self.is(kind);
        if found {
            self.advance();
        }
        found
    }

    #[cold]
    fn unexpected<T>(&self, wanted: &str) -> Result<T> {
        let found = match self.tok.kind {
            Kind::Name => format!("`{}`", self.lexer.text(self.tok)),
            Kind::Int | Kind::Float => "a number".into(),
            Kind::Str | Kind::Format | Kind::Template | Kind::Piece | Kind::FormatEnd => "a string".into(),
            Kind::Bytes => "bytes".into(),
            Kind::Conversion => format!("`{}`", self.lexer.text(self.tok)),
            Kind::Newline => "the end of the line".into(),
            Kind::Indent => "extra indentation".into(),
            Kind::Dedent => "the end of the block".into(),
            Kind::End => "the end of the file".into(),
            kind => format!("`{}`", kind.spelling().unwrap_or_default()),
        };
        fail(format!("expected {wanted}, found {found}"), self.span(), "")
    }

    #[inline]
    fn expect(&mut self, kind: Kind) -> Result<Token> {
        if self.is(kind) {
            return Ok(self.advance());
        }
        self.unexpected(&format!("`{}`", kind.spelling().unwrap_or_default()))
    }

    #[inline]
    fn name(&mut self, wanted: &str) -> Result<Name> {
        if self.is(Kind::Name) {
            let token = self.advance();
            return Ok(Name { sym: token.sym, at: token.lo });
        }
        if self.tok.kind as usize >= Kind::Name as usize {
            return self.unexpected(wanted);
        }
        let title = format!("`{}` is a Python keyword, so it can't be used as a name", self.lexer.text(self.tok));
        fail(title, self.span(), "")
    }

    /// The name of a variable.
    #[inline]
    fn variable(&mut self, wanted: &str) -> Result<Name> {
        let name = self.name(wanted)?;
        Ok(Name { sym: self.meaning(name.sym), ..name })
    }

    /// The name of a variable that gets a value.
    #[inline]
    fn new_variable(&mut self, wanted: &str) -> Result<Name> {
        let name = self.name(wanted)?;
        self.hide_module(name.sym);
        let name = Name { sym: self.meaning(name.sym), ..name };
        self.give(name)?;
        Ok(name)
    }

    fn deeper(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return fail("this code is nested too deeply", self.span(), "");
        }
        Ok(())
    }

    /// Adds a statement before its parts are known. [`Parser::close`] completes it.
    #[inline]
    fn open(&mut self) -> StmtId {
        let id = self.next_stmt();
        self.tree.stmts.push(Stmt { kind: StmtKind::Pass, end: id });
        self.tree.stmt_spans.push(Span::new(self.tok.lo, self.tok.lo));
        id
    }

    #[inline]
    fn close(&mut self, id: StmtId, kind: StmtKind) {
        let index = id.0 as usize;
        self.tree.stmts[index] = Stmt { kind, end: self.next_stmt() };
        self.tree.stmt_spans[index].hi = self.last;
    }

    fn next_stmt(&self) -> StmtId {
        StmtId(self.tree.stmts.len() as u32)
    }

    fn statement(&mut self) -> Result<()> {
        if self.shown.is_some() {
            self.next_example();
        }
        match self.tok.kind {
            Kind::Def => self.function(Above::default()),
            Kind::If if self.depth == 0 && self.ahead.kind == Kind::Name && self.checks_types(self.ahead.sym) => {
                self.imports_for_types()
            }
            Kind::If => self.if_statement(),
            Kind::While => {
                let id = self.open();
                self.advance();
                let from = self.tree.exprs.len() as u32;
                // `while (line := read()):` tests at the start of each round: it is
                // `while True: if (line := read()): ... else: break`.
                let always = self.add(Expr::Bool(true), self.tok.lo);
                let (named, functions) = (self.tree.named.len(), self.tree.functions.len());
                let test = self.condition()?;
                if self.tree.named.len() == named {
                    let other = self.loop_body("while")?;
                    self.close(id, StmtKind::While { from, test, other });
                    return Ok(());
                }
                let inner = StmtId(id.0 + 1);
                self.tree.stmts.insert(inner.0 as usize, Stmt { kind: StmtKind::Pass, end: inner });
                self.tree.stmt_spans.insert(inner.0 as usize, self.tree.span(test));
                for stmt in &mut self.tree.stmts[inner.0 as usize + 1..] {
                    stmt.end = StmtId(stmt.end.0 + 1);
                }
                for function in &mut self.tree.functions[functions..] {
                    function.body = (StmtId(function.body.0.0 + 1), StmtId(function.body.1.0 + 1));
                }
                let other = self.loop_body("while")?;
                let mut at = other;
                while at < self.next_stmt() {
                    let Stmt { kind, end } = self.tree[at];
                    at = match kind {
                        StmtKind::Break | StmtKind::Continue => {
                            let what = "leaving another loop in the `else` of a loop with `:=` is";
                            return unsupported(what, self.tree.stmt_span(at));
                        }
                        // What is in a loop or a function of its own only leaves that.
                        StmtKind::For { other, .. } | StmtKind::While { other, .. } => other,
                        StmtKind::Def(_) | StmtKind::Class(_) => end,
                        _ => StmtId(at.0 + 1),
                    };
                }
                let leave = self.open();
                self.close(leave, StmtKind::Break);
                self.close(inner, StmtKind::If { test, other });
                let end = self.next_stmt();
                self.close(id, StmtKind::While { from, test: always, other: end });
                Ok(())
            }
            Kind::For => self.for_statement(self.tok.lo),
            Kind::Else | Kind::Elif | Kind::Except | Kind::Finally => {
                let word = self.lexer.text(self.tok);
                let owner = if matches!(self.tok.kind, Kind::Else | Kind::Elif) { "if" } else { "try" };
                let title = format!("this `{word}` has no matching `{owner}`");
                fail(title, self.span(), "check its indentation")
            }
            Kind::Indent => fail("this line is indented for no reason", self.span(), ""),
            Kind::Name if self.is_match() => self.match_statement(),
            Kind::At => self.decorated(),
            Kind::Class => self.class(Above::default()),
            Kind::Try => {
                if self.optional_import()? {
                    return Ok(());
                }
                self.need_prelude()?;
                self.try_statement()
            }
            Kind::With => self.with_statement(false),
            Kind::Async => self.async_statement(Above::default()),
            _ => self.simple_line(),
        }
    }

    /// `for target in items:`, from the `for` on. An `async for` starts before that.
    fn for_statement(&mut self, lo: u32) -> Result<()> {
        let (id, is_async) = (self.open(), lo < self.tok.lo);
        self.tree.stmt_spans[id.0 as usize].lo = lo;
        self.advance();
        let (mut target, mut parts) = self.loop_target()?;
        let kept = self.kept.len();
        if !self.eat(Kind::In) {
            return self.unexpected("`in`");
        }
        let at = self.tok.lo;
        let items = self.expression_list()?;
        let items = if is_async { self.async_items(items, at) } else { items };
        if self.shown.is_some() {
            match parts.is_empty() {
                true => target = self.set_by_example(target),
                false => self.several_by_example(&mut parts),
            }
        }
        let kept = self.kept.split_off(kept);
        if !parts.is_empty() {
            let whole = self.add(Expr::Name(target.sym), target.at);
            self.tree.expr_spans[whole.index()] = self.tree.name_span(target);
            self.take_apart(parts, whole);
        }
        let other = self.loop_body("for")?;
        self.stay_as_they_are(kept, id)?;
        self.close(id, StmtKind::For { target, items, other });
        Ok(())
    }

    fn if_statement(&mut self) -> Result<()> {
        let id = self.open();
        self.advance();
        let is_outside = self.depth == 0 && !self.in_function && self.class.is_none() && self.shown.is_none();
        let test = self.condition()?;
        if is_outside && matches!(self.tree[test], Expr::IsMain) {
            return self.main_part(id, test);
        }
        self.block("if")?;
        let other = self.next_stmt();
        if self.is(Kind::Elif) {
            self.deeper()?;
            self.if_statement()?;
            self.depth -= 1;
        } else if self.is(Kind::Else) && self.ahead.kind == Kind::If {
            let span = Span::new(self.tok.lo, self.ahead.hi);
            let problem = Diagnostic::new("E0102", "`else if` is written `elif` in Python", span, "");
            return Err(Box::new(problem.fix("use `elif`", vec![(span, "elif".into())])));
        } else {
            self.else_block()?;
        }
        self.close(id, StmtKind::If { test, other });
        Ok(())
    }

    /// The rest of `if __name__ == "__main__":` in the file that is run. All that is in there runs
    /// once and in order, so it is read as if it stood outside of any block. It can have classes,
    /// and import files that nothing before it needed.
    fn main_part(&mut self, id: StmtId, test: ExprId) -> Result<()> {
        self.empty_if(id, test);
        self.lines_here("if")?;
        if matches!(self.tok.kind, Kind::Elif | Kind::Else) {
            let (id, lo) = (self.open(), self.tok.lo);
            let test = self.add(Expr::IsMain, lo);
            self.empty_if(id, test);
            self.deeper()?;
            if self.is(Kind::Elif) { self.if_statement() } else { self.else_block() }?;
            self.depth -= 1;
            self.tree.stmts[id.0 as usize].end = self.next_stmt();
        }
        Ok(())
    }

    /// An `if` with nothing but `pass` in it so far.
    fn empty_if(&mut self, id: StmtId, test: ExprId) {
        let nothing = self.open();
        self.close(nothing, StmtKind::Pass);
        self.close(id, StmtKind::If { test, other: self.next_stmt() });
    }

    fn else_block(&mut self) -> Result<()> {
        if self.eat(Kind::Else) { self.block("else") } else { Ok(()) }
    }

    fn try_statement(&mut self) -> Result<()> {
        let id = self.open();
        let word = self.advance();
        self.block("try")?;
        let handlers = self.next_stmt();
        let mut catches_all = None;
        if self.is(Kind::Except) && self.ahead.kind == Kind::Star {
            self.star_handlers()?;
        }
        while self.is(Kind::Except) {
            if let Some(span) = catches_all {
                let problem = Diagnostic::new("E0102", "this `except` is never reached", self.span(), "");
                return Err(Box::new(problem.also(span, "this one handles everything, so it has to be the last")));
            }
            catches_all = self.handler()?;
        }
        let other = self.next_stmt();
        if other != handlers {
            self.else_block()?;
        }
        let last = self.next_stmt();
        if self.eat(Kind::Finally) {
            let outer = (self.no_return, self.no_break, self.in_star);
            (self.no_return, self.no_break, self.in_star) = (true, true, false);
            self.block("finally")?;
            (self.no_return, self.no_break, self.in_star) = outer;
        } else if other == handlers {
            let problem = Diagnostic::new("E0102", "this `try` handles nothing", Span::new(word.lo, word.hi), "");
            return Err(Box::new(problem.help("add an `except` or a `finally` after its block")));
        }
        self.close(id, StmtKind::Try { handlers, other, last });
        Ok(())
    }

    /// `except classes as name:` and its block. Returns where it is if it handles everything.
    fn handler(&mut self) -> Result<Option<Span>> {
        let id = self.open();
        let word = self.advance();
        if self.is(Kind::Star) {
            return fail("a `try` has either `except` or `except*`", self.span(), "the ones above have no `*`");
        }
        let lo = self.tok.lo;
        let classes = if self.is(Kind::Colon) { None } else { Some(self.expression_list()?) };
        let mut name = None;
        if self.is(Kind::As) {
            if let Some(Expr::Tuple(_)) = classes.map(|c| self.tree[c])
                && self.lexer.snippet(Span::new(lo, lo + 1)) != "("
            {
                let span = Span::new(lo, self.last);
                let edits = vec![(span.before(), "(".into()), (span.after(), ")".into())];
                let problem = Diagnostic::new("E0102", "several classes before `as` need parentheses", span, "");
                return Err(Box::new(problem.fix("add them", edits)));
            }
            self.advance();
            let outer = self.name("a name for the exception")?;
            let inner = self.tree.symbols.fresh(self.tree.name(outer));
            self.renamed.push((outer.sym, inner));
            name = Some(Name { sym: inner, at: outer.at });
        }
        self.block("except")?;
        self.renamed.truncate(self.renamed.len() - name.is_some() as usize);
        self.close(id, StmtKind::Except { classes, name });
        Ok(classes.is_none().then_some(Span::new(word.lo, word.hi)))
    }

    /// The test of an `if` or `while`, where `=` is a likely mistake.
    fn condition(&mut self) -> Result<ExprId> {
        let test = self.named_expression()?;
        if self.is(Kind::Assign) {
            let span = self.span();
            let problem = Diagnostic::new("E0102", "`=` sets a variable, it doesn't compare", span, "");
            // Everything else is clear, so the block can still be read.
            self.note(problem.fix("use `==` to compare", vec![(span, "==".into())]));
            self.advance();
            self.expression()?;
        }
        Ok(test)
    }

    /// The body of a loop and its `else`. Returns where the `else` starts.
    fn loop_body(&mut self, owner: &str) -> Result<StmtId> {
        let outer = (self.in_loop, self.no_break);
        (self.in_loop, self.no_break) = (true, false);
        self.watch();
        self.block(owner)?;
        (self.in_loop, self.no_break) = outer;
        let other = self.next_stmt();
        self.else_block()?;
        Ok(other)
    }

    fn block(&mut self, owner: &str) -> Result<()> {
        let bound = self.bound.len();
        self.lines(owner)?;
        // What an example imports is there for the ones after it.
        if self.shown.is_none() || self.depth != 1 {
            self.unbind(bound);
        }
        Ok(())
    }

    fn lines(&mut self, owner: &str) -> Result<()> {
        self.deeper()?;
        self.lines_here(owner)?;
        self.depth -= 1;
        Ok(())
    }

    /// The lines after a `:`, which count as if they were around it.
    fn lines_here(&mut self, owner: &str) -> Result<()> {
        if !self.eat(Kind::Colon) {
            if !self.is(Kind::Newline) {
                return self.unexpected("`:`");
            }
            let end = Span::new(self.last, self.last);
            let problem = Diagnostic::new("E0102", format!("this `{owner}` line needs a `:`"), end, "");
            // Everything else is clear, so the block can still be read.
            self.note(problem.fix("add it at the end", vec![(end, ":".into())]));
        }
        if !self.eat(Kind::Newline) {
            return self.simple_line();
        }
        if !self.is(Kind::Indent) {
            let title = format!("expected an indented block after `{owner}`");
            let problem = Diagnostic::new("E0102", title, self.span(), "");
            return Err(Box::new(problem.help("write `pass` for an empty block")));
        }
        self.advance();
        self.statements()?;
        if self.is(Kind::Dedent) {
            // The end of a block has no text, so `last` stays at the last statement.
            let last = self.last;
            self.advance();
            self.last = last;
        }
        Ok(())
    }

    fn function(&mut self, mut above: Above<'a>) -> Result<()> {
        let lo = self.tok.lo;
        let is_inner = self.in_function || self.in_loop || self.depth > self.class.is_some() as u32;
        let class = if is_inner { None } else { self.class };
        let is_wrapped = !above.wrappers.is_empty() && class.is_none();
        if is_inner && above.renamed == [None; 4] {
            above.renamed = self.renamed_later()?;
        }
        let (id, number, defaults) = (self.open(), self.new_function(), self.defaults.len());
        let generic = self.start_generic();
        let generic = generics::Start { functions: number, ..generic };
        let start = is_inner.then(|| self.add(Expr::Skip(ExprId::PLACEHOLDER), lo));
        let is_async = self.eat(Kind::Async);
        let def = self.advance().lo;
        let mut name = self.name("a function name")?;
        name.sym = above.name.unwrap_or(name.sym);
        if class.is_some() && matches!(name.sym, Sym::INIT_SUBCLASS | Sym::CLASS_GETITEM | Sym::NEW) {
            // Python makes class methods of them, or as good as that.
            above.kind = MethodKind::Class;
        }
        if class.is_some() && name.sym == Sym::DEL {
            // An exception from there is printed, whether the program has any or not.
            self.need_prelude()?;
        }
        let is_set_up = self.in_tests && !is_inner && self.tree.name(name) == "setUp";
        if self.in_tests && !is_inner {
            name = self.name_in_tests(name)?;
        }
        let mut is_version = false;
        let cached = above.is_cached.then_some(name.sym);
        if is_inner || is_wrapped {
            self.hide_module(name.sym);
            name.sym = self.meaning(name.sym);
            self.give(name)?;
        } else if let Some(version) = above.version {
            name.sym = version;
        } else if let Some(Overload { number: number @ 1.., .. }) = above.overload {
            is_version = true;
            name.sym = match class {
                Some(_) => self.name_of_version(name.sym, number),
                None => self.tree.symbols.fresh(self.tree.name(name)),
            };
        } else if class.is_none() {
            name = self.define(name)?;
            is_version = self.in_library && self.last_defined.replace(name.sym) == Some(name.sym);
            if is_version {
                name.sym = self.tree.symbols.fresh(self.tree.name(name));
            }
        } else if let Some(property) = above.sets.or(above.deletes) {
            name.sym = self.accessor_of(property, name, above.deletes.is_some())?;
        } else if above.is_cached {
            self.check_replaces(name, None)?;
            name.sym = self.tree.symbols.fresh(self.tree.name(name));
            self.tree.apart.push(name.sym);
        } else if self.in_library {
            name.sym = self.private(name.sym);
            is_version = self.last_defined.replace(name.sym) == Some(name.sym);
            if is_version {
                name.sym = self.tree.symbols.fresh(self.tree.name(name));
            }
        } else {
            self.check_replaces(name, None)?;
        }
        // What everybody else finds under this name is made of the function.
        let found = above.is_dispatched.then_some(name);
        if found.is_some() {
            let is_alone = above.kind == MethodKind::Object && above.wrappers.is_empty() && above.overload.is_none();
            if !is_alone || is_inner || is_version || above.is_cached {
                return unsupported("this decorator next to others or inside other code is", self.tree.name_span(name));
            }
            name.sym = self.tree.symbols.fresh(self.tree.name(name));
            self.tree.apart.push(name.sym);
        }
        let in_header = std::mem::replace(&mut self.in_header, true);
        let way = match &above.overload {
            Some(overload) => {
                let (way, start) = (self.way(overload)?, generic.renamed);
                self.same_type_parameters(start)?;
                name.at = way.name.at;
                Some(way)
            }
            None => {
                self.type_parameters()?;
                None
            }
        };
        let wrapped = Name { sym: cached.unwrap_or(name.sym), ..name };
        if is_wrapped {
            // Everybody else gets what its decorators make of it.
            name.sym = self.tree.symbols.fresh(self.tree.name(name));
        }
        let outer = self.enter_function();
        self.starts_waiting(is_async, def, class.is_some() && name.sym == Sym::AWAIT && !self.in_library);
        self.expect(Kind::OpenParen)?;
        self.takes_any = Some(false);
        let shared = self.tree.shared.len() as u32;
        let is_exit = class.is_some() && matches!(name.sym, Sym::EXIT | Sym::ASYNC_EXIT);
        // Its own name stands for itself in there.
        let mut params = if is_inner { vec![itself(name)] } else { vec![] };
        if is_exit && !self.is(Kind::CloseParen) {
            self.parameter(&mut params, Given::ByPlaceOrName, Of::Function)?;
            if self.eat(Kind::Comma) && !self.is(Kind::CloseParen) {
                self.exit_parameters(&mut params)?;
            }
        } else {
            self.parameters(&mut params, Kind::CloseParen, if is_inner { Of::Inner } else { Of::Function })?;
        }
        self.expect(Kind::CloseParen)?;
        self.takes_any = None;
        if let (Some(_), Some(object), false) = (class, params.first(), above.kind == MethodKind::Static) {
            self.note_own_object(object.name);
        }
        let has_result = self.eat(Kind::Arrow);
        let never_ends = has_result && self.is(Kind::Name) && self.helper(self.tok.sym) == Some(Helper::Never);
        let mut returns = match has_result {
            // Nothing comes back, which is `None` for whoever asks for a type.
            true if never_ends => {
                let at = self.advance().lo;
                Some(self.add(Expr::NoneValue, at))
            }
            true => Some(self.annotation()?),
            false => None,
        };
        let mut header = Span::new(lo, self.last);
        if let Some(way) = way {
            self.with_types(&mut params, &way)?;
            (returns, header) = (Some(way.returns), way.header);
            if let Some(shared) = self.tree.shared.get(shared as usize) {
                let what = "a default that has to be computed next to `@overload` is";
                return unsupported(what, self.tree.span(shared.value));
            }
        }
        self.in_header = in_header;
        if self.has_type_params(&generic) && (is_inner || !above.wrappers.is_empty()) {
            let what =
                if is_inner { "a generic function inside other code is" } else { "a decorated generic function is" };
            return unsupported(what, self.tree.name_span(name));
        }
        // At the top of a module, that is a variable like any other.
        let renamed = above.renamed.map(|name| {
            let name = name?;
            if !is_inner {
                return Some(name.sym);
            }
            self.take_along_value(name);
            Some(self.tree.symbols.fresh(self.tree.name(name)))
        });
        let (stmts, exprs) = (self.next_stmt(), self.tree.exprs.len() as u32);
        let is_native = self.in_library && class.is_none() && self.ahead.kind == Kind::Ellipsis;
        let unbound = self.unbound.len();
        self.sees_scope = false;
        if self.warner.is_some() && !is_async && above.overload.is_none() {
            self.know_caller(name, above.kind, &mut params, above.deprecated)?;
        } else if let Some(span) = above.deprecated {
            return unsupported("`@deprecated` for a function like this is", span);
        }
        self.exit_values();
        self.start_group(name, &params)?;
        if let Some(span) = above.deprecated {
            self.warn_of_deprecated(span)?;
        }
        let first = self.next_stmt();
        self.block("def")?;
        self.note_doc(name, first);
        self.check_caller()?;
        self.check_bound(unbound, header, &params)?;
        self.check_async_generator(stmts)?;
        let yields = self.yields;
        returns = self.end_own_await(stmts, returns, header)?;
        if class.is_some() && name.sym == Sym::ITER {
            self.end_own_iterator(stmts, &params, returns);
        }
        let (is_async, talks) = self.waiting_remarks(yields);
        let is_passed = params.last().is_some_and(|param| param.given == Given::All);
        let sees_call = is_passed && self.end_passed(stmts, exprs)?;
        self.told = None;
        // A method of a protocol without any code only says what others have to have.
        let says_nothing = |stmt: &Stmt| match stmt.kind {
            StmtKind::Expr(value) => matches!(self.tree[value], Expr::Str(_)),
            kind => matches!(kind, StmtKind::Pass),
        };
        let is_empty = self.tree.stmts[stmts.0 as usize..].iter().all(says_nothing);
        let is_abstract = above.remarks.is_abstract || is_empty && self.in_protocol && !is_inner;
        let gives_none = returns.is_some_and(|ty| matches!(self.tree[ty], Expr::NoneValue));
        let is_refused = self.in_library && self.tree.refusal(stmts).is_some();
        self.tree.functions[number as usize] = Function {
            name,
            params: self.keep_params(&params),
            returns,
            file: self.file as u32,
            header,
            body: (stmts, self.next_stmt()),
            exprs: (exprs, self.tree.exprs.len() as u32),
            class,
            yields: self.yields,
            kind: above.kind,
            remarks: Remarks {
                is_native,
                is_version,
                is_refused,
                is_abstract,
                has_code: is_abstract && (!is_empty || gives_none),
                sees_call,
                renamed,
                is_overload: above.overload.is_some(),
                never_ends,
                is_set_up,
                is_async,
                talks,
                ..above.remarks
            },
            defaults: List { start: shared, len: self.tree.shared.len() as u32 - shared },
            inner: is_inner.then_some(Inner {
                outer: outer.function,
                taken: List::default(),
                is_lambda: false,
                is_alone: true,
            }),
            ..NO_FUNCTION
        };
        self.leave_function(outer);
        self.close(id, StmtKind::Def(number));
        self.tree.functions[number as usize].generic = self.end_generic(generic, Item::Function(number), id);
        let given = above.renamed.iter().flatten().count();
        let takes_more = self.defaults.len() > defaults + 2 * given;
        let made = start.map(|start| {
            let value = self.closure(start, number, defaults);
            self.set_function(name, value, header)
        });
        if class.is_none() && above.wrappers.is_empty() && !takes_more {
            let given = above.renamed;
            self.last_function = Some(about::LastFunction { name, number, made, given, next: self.next_stmt() });
        }
        self.check_managers(number)?;
        if above.remarks.is_async_manager {
            if is_inner || !above.wrappers.is_empty() {
                return unsupported("`@asynccontextmanager` for a function like this is", self.tree.name_span(name));
            }
            self.managed(number)?;
        } else if is_wrapped {
            self.wrapped(wrapped, name, &above.wrappers)?;
        } else if cached.is_some() {
            if let Some(&wrapper) = above.wrappers.first() {
                return unsupported("a decorator next to `cached_property` is", wrapper);
            }
            self.keep_result(wrapped, number)?;
        } else if !above.wrappers.is_empty() {
            self.forward(number, above.wrappers)?;
        }
        if let Some(found) = found {
            self.dispatch(found, number)?;
        }
        Ok(())
    }

    /// Everything between the parentheses of a `def`, or after `lambda`, up to `end`.
    fn parameters(&mut self, params: &mut Vec<Param>, end: Kind, of: Of) -> Result<()> {
        let first = params.len();
        while !self.is(end) {
            let is_named = params.last().is_some_and(|p| matches!(p.given, Given::ByName | Given::Rest | Given::Parts));
            match self.tok.kind {
                Kind::StarStar => {
                    self.advance();
                    self.parameter(params, Given::Others, of)?;
                    self.eat(Kind::Comma);
                    if !self.is(end) {
                        return fail("nothing can follow a parameter with `**`", self.span(), "");
                    }
                    break;
                }
                Kind::Slash if params.len() > first && !is_named && params[first].given == Given::ByPlaceOrName => {
                    params.iter_mut().for_each(|p| p.given = Given::ByPlace);
                    self.advance();
                }
                Kind::Star if !is_named && self.ahead.kind == Kind::Comma => {
                    self.advance();
                    self.advance();
                    if !self.is(Kind::Name) {
                        return fail("a parameter has to follow the `*`", self.span(), "");
                    }
                    self.parameter(params, Given::ByName, of)?;
                }
                Kind::Star if !is_named => {
                    self.advance();
                    self.parameter(params, Given::Rest, of)?;
                    self.passed_params(params)?;
                }
                _ => self.parameter(params, if is_named { Given::ByName } else { Given::ByPlaceOrName }, of)?,
            }
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        Ok(())
    }

    fn keep_params(&mut self, params: &[Param]) -> List {
        let start = self.tree.params.len() as u32;
        self.tree.params.extend_from_slice(params);
        List { start, len: params.len() as u32 }
    }

    fn parameter(&mut self, params: &mut Vec<Param>, given: Given, of: Of) -> Result<()> {
        let name = self.name("a parameter name")?;
        self.here().hidden.push(name.sym);
        let name = Name { sym: self.meaning_of_parameter(name.sym), ..name };
        // The first one of an inner function isn't written there.
        let hidden = usize::from(!matches!(of, Of::Function | Of::Overload));
        if let Some(same) = params.iter().skip(hidden).find(|p| p.name.sym == name.sym) {
            let title = format!("two parameters are named `{}`", self.tree.name(name));
            let problem = Diagnostic::new("E0102", title, self.tree.name_span(name), "");
            return Err(Box::new(problem.also(self.tree.name_span(same.name), "the first one")));
        }
        if let Some(itself) = params.first_mut().filter(|p| hidden > 0 && p.name.sym == name.sym) {
            itself.name.sym = self.tree.symbols.fresh(self.tree.symbols.name(name.sym));
        }
        let is_named = matches!(given, Given::ByName | Given::Rest | Given::Others);
        let after_default = !is_named && params.last().is_some_and(|p| p.default.is_some());
        let ty = match of != Of::Lambda && self.eat(Kind::Colon) {
            // `*args: *Ts`
            true if given == Given::Rest && self.eat(Kind::Star) => {
                let types = self.annotation()?;
                Some(self.add(Expr::Spread(types), self.tree.span(types).lo))
            }
            true => Some(self.annotation()?),
            false => None,
        };
        let (ty, given) = match ty.map(|ty| self.tree[ty]) {
            Some(Expr::Spread(types)) if given == Given::Rest => match self.tree[types] {
                // `*args: *tuple[int, ...]` is a longer way to write `*args: int`.
                Expr::Item { index, .. } if let Expr::Spread(item) = self.tree[index] => (Some(item), given),
                _ => (ty, Given::Parts),
            },
            Some(Expr::Spread(ty)) => return unsupported("`Unpack` for this parameter is", self.tree.span(ty)),
            _ => (ty, given),
        };
        if self.is(Kind::Assign) && matches!(given, Given::Rest | Given::Others) {
            let star = if given == Given::Rest { "*" } else { "**" };
            return fail(format!("a parameter with a `{star}` can't have a default"), self.span(), "");
        }
        let default = match self.eat(Kind::Assign) {
            // Whoever has the protocol says what it really is.
            true if of == Of::Overload || self.in_protocol && self.is(Kind::Ellipsis) => {
                self.pass_default();
                Some(ExprId::PLACEHOLDER)
            }
            true if of != Of::Function => Some(self.default_of_inner(name)?),
            true => Some(self.default(name, ty, true)?),
            false => None,
        };
        if default.is_none() && after_default {
            let title = "a parameter without a default can't follow one that has a default";
            return fail(title, self.tree.name_span(name), "");
        }
        params.push(Param { name, ty, default, given });
        Ok(())
    }

    /// Statements without a block, separated by semicolons.
    fn simple_line(&mut self) -> Result<()> {
        loop {
            self.simple()?;
            if !self.eat(Kind::Semicolon) || self.is(Kind::Newline) {
                break;
            }
        }
        self.end_of_line()
    }

    fn end_of_line(&mut self) -> Result<()> {
        match self.tok.kind {
            Kind::Newline => {
                let last = self.last;
                self.advance();
                self.last = last;
                Ok(())
            }
            Kind::End => Ok(()),
            _ => self.unexpected("the end of the line"),
        }
    }

    fn simple(&mut self) -> Result<()> {
        match self.tok.kind {
            // Most statements start with a name. The next token says if it is set.
            Kind::Name
                if matches!(self.ahead.kind, Kind::Import | Kind::From) && self.lexer.text(self.tok) == "lazy" =>
            {
                self.lazy_import()
            }
            Kind::Name if self.tok.sym == Sym::TYPE && self.ahead.kind == Kind::Name => self.type_statement(),
            Kind::Name if self.tok.sym == Sym::EXEC && self.is_exec() => self.exec(),
            Kind::Name if self.tok.sym == Sym::GLOBALS => {
                self.sets_global()?;
                self.expression_statement()
            }
            Kind::Name => match self.ahead.kind {
                Kind::Assign => {
                    let written = self.tok.sym;
                    let name = self.new_variable("a name")?;
                    if self.ahead.kind == Kind::Name
                        && self.starts_alias(name.sym)
                        && self.plain_alias(Name { sym: written, ..name })?
                    {
                        return Ok(());
                    }
                    if self.ahead.kind == Kind::Name && self.makes_type_var(self.ahead.sym) {
                        return self.type_variable(written, name);
                    }
                    if self.ahead.kind == Kind::Name && self.makes_new_type(self.ahead.sym) {
                        return self.new_type(Name { sym: written, ..name });
                    }
                    if self.ahead.kind == Kind::Name {
                        self.needs_class(self.ahead.sym)?;
                        if self.makes_tuple() {
                            return self.tuple_class(Name { sym: written, ..name });
                        }
                        if self.makes_data() {
                            return self.data_class(Name { sym: written, ..name });
                        }
                        if self.makes_enum() {
                            return self.enum_of_call(Name { sym: written, ..name });
                        }
                    }
                    self.assignment(Target::Name(name), name.at)
                }
                Kind::Colon => {
                    let written = self.tok;
                    let name = self.new_variable("a name")?;
                    if self.ahead.kind == Kind::Name && self.names_type(self.ahead.sym) {
                        return self.declared_alias(Name { sym: written.sym, at: written.lo });
                    }
                    self.declaration(Target::Name(name), name.at)
                }
                _ => match updates(self.ahead.kind) {
                    Some(op) => {
                        let name = self.variable("a name")?;
                        self.update(Target::Name(name), name.at, op)
                    }
                    None => self.expression_statement(),
                },
            },
            // `...` stands for code that isn't there.
            Kind::Pass | Kind::Ellipsis => {
                let id = self.open();
                self.advance();
                self.close(id, StmtKind::Pass);
                Ok(())
            }
            Kind::Break | Kind::Continue => {
                if !self.in_loop {
                    let title = format!("`{}` only works inside a loop", self.lexer.text(self.tok));
                    return fail(title, self.span(), "");
                }
                if self.no_break {
                    return self.leaves_finally();
                }
                let id = self.open();
                let word = self.advance().kind;
                self.close(id, if word == Kind::Break { StmtKind::Break } else { StmtKind::Continue });
                Ok(())
            }
            Kind::Return => {
                if !self.in_function {
                    return fail("`return` only works inside a function", self.span(), "");
                }
                if self.no_return {
                    return self.leaves_finally();
                }
                self.watch_return();
                let id = self.open();
                self.advance();
                let ends = matches!(self.tok.kind, Kind::Newline | Kind::End | Kind::Semicolon);
                let value = if ends { None } else { Some(self.expression_list()?) };
                if value.is_some_and(|value| !matches!(self.tree[value], Expr::NoneValue)) {
                    self.returns_value();
                }
                self.close(id, StmtKind::Return(value));
                Ok(())
            }
            Kind::Assert => {
                let id = self.open();
                self.advance();
                let test = self.expression()?;
                let message = if self.eat(Kind::Comma) { Some(self.expression()?) } else { None };
                self.close(id, StmtKind::Assert { test, message });
                Ok(())
            }
            Kind::Import | Kind::From => self.import(),
            Kind::Raise => {
                self.need_prelude()?;
                let id = self.open();
                self.advance();
                let ends = matches!(self.tok.kind, Kind::Newline | Kind::End | Kind::Semicolon);
                let value = if ends { None } else { Some(self.expression()?) };
                let cause = if !ends && self.eat(Kind::From) { Some(self.expression()?) } else { None };
                self.close(id, StmtKind::Raise { value, cause });
                Ok(())
            }
            Kind::Global => loop {
                let id = self.open();
                self.advance();
                let name = self.variable("the name of a variable")?;
                if name.sym.is_shared() {
                    return self.need_own(name);
                }
                self.close(id, StmtKind::Global(name));
                if !self.is(Kind::Comma) {
                    return Ok(());
                }
            },
            Kind::Del => loop {
                let id = self.open();
                self.advance();
                let is_last = matches!(self.ahead.kind, Kind::Comma | Kind::Newline | Kind::End | Kind::Semicolon);
                if self.is(Kind::Name) && is_last {
                    let name = self.variable("the name of a variable")?;
                    self.take_away(name.sym);
                    self.close(id, StmtKind::Forget(name));
                } else {
                    let place = self.operators(COMPARE + 1)?;
                    if !matches!(self.tree[place], Expr::Item { .. } | Expr::Attribute { .. }) {
                        return unsupported("`del` for this is", self.tree.span(place));
                    }
                    self.close(id, StmtKind::Delete(place));
                }
                if !self.is(Kind::Comma) {
                    return Ok(());
                }
            },
            Kind::Nonlocal => loop {
                let id = self.open();
                self.advance();
                let name = self.variable("the name of a variable")?;
                if !self.in_inner {
                    let title = "`nonlocal` only works in a function inside of another one";
                    return fail(title, self.tree.name_span(name), "");
                }
                self.close(id, StmtKind::Nonlocal(name));
                if !self.is(Kind::Comma) {
                    return Ok(());
                }
            },
            Kind::Yield => self.yield_statement(),
            Kind::Def | Kind::Class | Kind::If | Kind::For | Kind::While | Kind::Try | Kind::With | Kind::Async => {
                let title = format!("`{}` must start on its own line", self.lexer.text(self.tok));
                fail(title, self.span(), "")
            }
            _ => self.expression_statement(),
        }
    }

    /// Python warns about this, because an exception on its way out would be lost.
    #[cold]
    fn leaves_finally<T>(&self) -> Result<T> {
        let what = if self.in_star { "an `except*`" } else { "a `finally`" };
        let title = format!("`{}` can't leave {what}", self.lexer.text(self.tok));
        let problem = Diagnostic::new("E0102", title, self.span(), "an exception would get lost here");
        Err(Box::new(problem.help("move it after the whole `try`")))
    }

    /// `target = value`, with the target already read. Each further one in `a = b = value`
    /// becomes a statement of its own.
    fn assignment(&mut self, first: Target, lo: u32) -> Result<()> {
        if let Target::Place(place) = first
            && let Some(what) = self.sets_detail(place)
        {
            return self.set_detail(place, what, lo);
        }
        let mut all: Vec<StmtId> = vec![];
        let (mut target, mut lo) = match first {
            Target::Several(targets) => return self.unpacking(targets, lo, vec![]),
            first => (first, lo),
        };
        // The value is filled in when it is known.
        let same = |target: Target, value: ExprId| match target {
            Target::Name(target) => StmtKind::AssignSame { target, value },
            Target::Place(place) => StmtKind::PutSame { place, value },
            _ => unreachable!("these are set from a variable"),
        };
        let value = loop {
            let id = self.open();
            all.push(id);
            self.tree.stmt_spans[id.0 as usize].lo = lo;
            if let Target::Several(targets) = target {
                let before = all.iter().filter_map(|&id| match self.tree[id].kind {
                    StmtKind::AssignSame { target, .. } => {
                        Some((Target::Name(target), self.tree.stmt_spans[id.0 as usize]))
                    }
                    StmtKind::PutSame { place, .. } => {
                        Some((Target::Place(place), self.tree.stmt_spans[id.0 as usize]))
                    }
                    _ => None,
                });
                let before = before.collect();
                self.tree.stmts.truncate(all[0].0 as usize);
                self.tree.stmt_spans.truncate(all[0].0 as usize);
                return self.unpacking(targets, lo, before);
            }
            self.tree.stmts[id.0 as usize].kind = same(target, ExprId::PLACEHOLDER);
            self.expect(Kind::Assign)?;
            lo = self.tok.lo;
            if self.is(Kind::Name) && self.ahead.kind == Kind::Assign {
                target = Target::Name(self.new_variable("a name")?);
                continue;
            }
            let value = self.right_side()?;
            if !self.is(Kind::Assign) {
                break value;
            }
            target = self.target(value)?;
        };
        if all.len() == 1 && self.save_partial(all[0], value) {
            return Ok(());
        }
        let value = match self.tree[all[0]].kind {
            StmtKind::PutSame { place, .. } if all.len() == 1 => self.items_of_slice(place, value),
            _ => value,
        };
        for &id in &all {
            if let (true, StmtKind::AssignSame { target, .. }) = (self.shown.is_some(), self.tree[id].kind) {
                self.tree.stmts[id.0 as usize].kind = same(Target::Name(self.set_by_example(target)), value);
            }
            let kind = match self.tree[id].kind {
                StmtKind::AssignSame { target, .. } if id == all[0] => StmtKind::Assign { target, value },
                StmtKind::AssignSame { target, .. } => StmtKind::AssignSame { target, value },
                StmtKind::PutSame { place, .. } if id == all[0] => StmtKind::Put { place, value },
                StmtKind::PutSame { place, .. } => StmtKind::PutSame { place, value },
                _ => unreachable!("only targets were added"),
            };
            self.tree.stmts[id.0 as usize] = Stmt { kind, end: StmtId(id.0 + 1) };
            self.tree.stmt_spans[id.0 as usize].hi = self.last;
        }
        if let ([id], StmtKind::Assign { target, value }) = (&all[..], self.tree[all[0]].kind) {
            debug_assert_eq!(all[0], *id);
            self.note_sentinel(target.sym, value);
        }
        Ok(())
    }

    /// What a slice is replaced with. Python makes a list of anything that isn't one.
    fn items_of_slice(&mut self, place: ExprId, value: ExprId) -> ExprId {
        let Expr::Item { index, .. } = self.tree[place] else { return value };
        let is_read_once = match self.tree[value] {
            Expr::Comprehension { gives: Gives::Each(_), .. } => true,
            Expr::Call { callee, .. } => {
                ["reversed", "range", "zip", "enumerate"].contains(&self.tree.symbols.name(callee))
            }
            _ => false,
        };
        if !is_read_once || !matches!(self.tree[index], Expr::Slice(_)) {
            return value;
        }
        self.call_with(Sym::of(Builtin::List), &[value], self.tree.span(value).lo)
    }

    /// `a, b = value`, with the targets already read. In `whole = a, b = value`, others come
    /// before them.
    fn unpacking(&mut self, mut targets: Vec<(Target, Span)>, lo: u32, before: Vec<(Target, Span)>) -> Result<()> {
        only_one_rest(&targets)?;
        self.expect(Kind::Assign)?;
        let has_more = self.is(Kind::Name) && self.ahead.kind == Kind::Assign;
        let value = if has_more { ExprId::PLACEHOLDER } else { self.right_side()? };
        if has_more || self.is(Kind::Assign) || !before.is_empty() {
            return self.unpacking_with_others((targets, lo), value, before);
        }
        self.several_by_example(&mut targets);
        self.unzip(value);
        let has_rest = targets.iter().any(|t| matches!(t.0, Target::Rest(_)));
        if !has_rest {
            self.gather_apart(value);
        }
        if let Expr::Comprehension { gives, .. } = &mut self.tree.exprs[value.index()]
            && let Gives::Each(way) = *gives
        {
            *gives = Gives::Parts(way, if has_rest { 0 } else { u8::try_from(targets.len()).unwrap_or(0) });
        }
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = lo;
        let mut parts = vec![];
        let whole = if self.match_up(&targets, value, &mut parts) {
            // `a, b = b, a` never needs the tuple itself.
            self.tree.exprs[value.index()] = Expr::NoneValue;
            None
        } else {
            parts.clear();
            self.parts(&targets, value, &mut parts);
            Some(value)
        };
        self.set_parts(targets, parts);
        self.close(id, StmtKind::Together { value: whole });
        Ok(())
    }

    /// The same with other targets before or after them. All of them get their value from a
    /// variable that nobody else can mention.
    #[cold]
    fn unpacking_with_others(
        &mut self,
        (first, lo): (Vec<(Target, Span)>, u32),
        mut value: ExprId,
        mut all: Vec<(Target, Span)>,
    ) -> Result<()> {
        let mut span = Span::new(lo, self.last);
        all.push((Target::Several(first), span));
        loop {
            let lo = self.tok.lo;
            if self.is(Kind::Name) && self.ahead.kind == Kind::Assign {
                let name = self.new_variable("a name")?;
                all.push((Target::Name(name), Span::new(lo, self.last)));
            } else if self.is(Kind::Assign) && value != ExprId::PLACEHOLDER {
                span = self.tree.span(value);
                all.push((self.target(value)?, span));
            } else if value != ExprId::PLACEHOLDER {
                break;
            } else {
                value = self.expression_list()?;
                continue;
            }
            value = ExprId::PLACEHOLDER;
            self.expect(Kind::Assign)?;
        }
        self.several_by_example(&mut all);
        let hidden = Name { sym: self.tree.symbols.fresh(self.lexer.snippet(self.tree.span(value))), at: lo };
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = lo;
        self.close(id, StmtKind::Assign { target: hidden, value });
        for (target, span) in all {
            let value = self.add(Expr::Name(hidden.sym), span.lo);
            self.tree.expr_spans[value.index()] = span;
            match target {
                Target::Several(targets) => {
                    only_one_rest(&targets)?;
                    self.take_apart(targets, value);
                }
                target => self.set_parts(vec![(target, span)], vec![value]),
            }
        }
        Ok(())
    }

    /// The same for the item of a loop.
    fn take_apart(&mut self, targets: Vec<(Target, Span)>, whole: ExprId) {
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = self.tree.span(whole).lo;
        let mut parts = vec![];
        self.parts(&targets, whole, &mut parts);
        self.set_parts(targets, parts);
        self.close(id, StmtKind::Together { value: Some(whole) });
        self.tree.stmt_spans[id.0 as usize].hi = self.tree.span(whole).hi;
    }

    /// Finds an expression for each target, if as many are written out.
    fn match_up(&mut self, targets: &[(Target, Span)], value: ExprId, parts: &mut Vec<ExprId>) -> bool {
        let Expr::Tuple(items) = self.tree[value] else { return false };
        let has_rest = targets.iter().any(|t| matches!(t.0, Target::Rest(_)));
        items.len as usize == targets.len()
            && !has_rest
            && targets.iter().zip(items.range()).all(|((target, _), item)| {
                let item = self.tree.items[item];
                match target {
                    Target::Several(targets) => self.match_up(targets, item, parts),
                    _ => {
                        parts.push(item);
                        true
                    }
                }
            })
    }

    /// Makes an expression for each target that stands for its part of a value.
    fn parts(&mut self, targets: &[(Target, Span)], of: ExprId, parts: &mut Vec<ExprId>) {
        for (index, (target, span)) in targets.iter().enumerate() {
            let part = self.add(part_for(targets, index, of), span.lo);
            self.tree.expr_spans[part.index()] = *span;
            match target {
                Target::Several(targets) => self.parts(targets, part, parts),
                _ => parts.push(part),
            }
        }
    }

    /// Adds a statement for each target.
    fn set_parts(&mut self, targets: Vec<(Target, Span)>, parts: Vec<ExprId>) {
        let (mut open, mut parts) = (targets, parts.into_iter());
        open.reverse();
        while let Some((target, span)) = open.pop() {
            let mut value = || parts.next().expect("there is one for each target");
            let kind = match target {
                Target::Name(target) => StmtKind::Assign { target, value: value() },
                Target::Place(place) => StmtKind::Put { place, value: value() },
                Target::Rest(target) => {
                    open.push((*target, span));
                    continue;
                }
                Target::Several(targets) => {
                    open.extend(targets.into_iter().rev());
                    continue;
                }
            };
            let id = self.open();
            self.close(id, kind);
            self.tree.stmt_spans[id.0 as usize] = span;
        }
    }

    /// The name before the `in` of a loop. For `for a, b in items`, that is one that nobody
    /// else can mention, along with its parts.
    fn loop_target(&mut self) -> Result<(Name, Vec<(Target, Span)>)> {
        let lo = self.tok.lo;
        let mut parts = self.names()?;
        only_one_rest(&parts)?;
        // With a comma after it, the one name takes something apart.
        if let [(Target::Name(name), span)] = parts[..]
            && self.last == span.hi
        {
            return Ok((name, vec![]));
        }
        // `for (a, b) in items`
        if let [(Target::Several(inner), _)] = &mut parts[..] {
            parts = std::mem::take(inner);
        }
        let sym = self.tree.symbols.fresh(self.lexer.snippet(Span::new(lo, self.last)));
        Ok((Name { sym, at: lo }, parts))
    }

    /// Names with commas between them, and maybe more of that in parentheses.
    fn names(&mut self) -> Result<Vec<(Target, Span)>> {
        let mut all = vec![];
        self.deeper()?;
        loop {
            let lo = self.tok.lo;
            let target = if self.eat(Kind::OpenParen) {
                let mut names = self.names()?;
                let is_one = names.len() == 1 && self.last == names[0].1.hi;
                self.expect(Kind::CloseParen)?;
                if is_one { names.remove(0).0 } else { Target::Several(names) }
            } else if self.eat(Kind::Star) {
                Target::Rest(Box::new(Target::Name(self.new_variable("a name for the rest")?)))
            } else {
                let name = self.new_variable("a name for each item")?;
                if matches!(self.tok.kind, Kind::Dot | Kind::OpenBracket) {
                    return unsupported("a loop that sets anything but a variable is", self.span());
                }
                Target::Name(name)
            };
            all.push((target, Span::new(lo, self.last)));
            if !self.eat(Kind::Comma) || matches!(self.tok.kind, Kind::In | Kind::CloseParen) {
                break;
            }
        }
        self.depth -= 1;
        Ok(all)
    }

    fn declaration(&mut self, target: Target, lo: u32) -> Result<()> {
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = lo;
        self.expect(Kind::Colon)?;
        if self.is_final(&target) {
            // Its value says what type it has.
            self.advance();
            self.advance();
            let value = self.expression_list()?;
            let kind = match target {
                Target::Name(target) => {
                    self.note_sentinel(target.sym, value);
                    StmtKind::Assign { target, value }
                }
                Target::Place(place) if matches!(self.tree[place], Expr::Attribute { .. }) => {
                    StmtKind::Put { place, value }
                }
                _ => return fail("only a variable or an attribute can be `Final`", Span::new(lo, self.last), ""),
            };
            self.close(id, kind);
            return Ok(());
        }
        let ty = self.annotation()?;
        let value = if self.eat(Kind::Assign) { Some(self.right_side()?) } else { None };
        let kind = match target {
            Target::Name(target) => StmtKind::Declare { target: self.set_by_example(target), ty, value },
            Target::Place(place) if matches!(self.tree[place], Expr::Attribute { .. }) => {
                StmtKind::PutTyped { place, ty, value }
            }
            Target::Rest(_) => unreachable!("it is one of several"),
            Target::Place(place) => return fail("an item can't have a type of its own", self.tree.span(place), ""),
            Target::Several(targets) => {
                return fail("several variables can't share one type", Span::new(lo, targets[0].1.hi), "");
            }
        };
        self.close(id, kind);
        Ok(())
    }

    fn update(&mut self, target: Target, lo: u32, op: BinaryOp) -> Result<()> {
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = lo;
        self.advance();
        let value = self.right_side()?;
        let kind = match target {
            Target::Name(target) => StmtKind::Update { target, op, value },
            Target::Place(place) => StmtKind::Change { place, op, value },
            Target::Several(_) | Target::Rest(_) => {
                return fail("only one place can be updated at a time", Span::new(lo, self.last), "");
            }
        };
        self.close(id, kind);
        Ok(())
    }

    /// An expression on its own, or a target such as `a.b = 1` or `(x) = 1`.
    fn expression_statement(&mut self) -> Result<()> {
        if self.is(Kind::Name) && self.ahead.kind == Kind::Walrus {
            let sign = Span::new(self.ahead.lo, self.ahead.hi);
            let problem = Diagnostic::new("E0102", "`:=` is only for a variable inside of an expression", sign, "");
            return Err(Box::new(problem.fix("use `=`", vec![(sign, "=".into())])));
        }
        let id = self.open();
        let lo = self.tok.lo;
        let value = self.expression_list()?;
        let update = updates(self.tok.kind);
        match self.tok.kind {
            Kind::Assign | Kind::Colon => {}
            _ if update.is_some() => {}
            _ => {
                let value = if self.shown.is_some() { self.show_value(value) } else { value };
                self.close(id, StmtKind::Expr(value));
                match self.tree[value] {
                    Expr::Call { callee: Sym::SYS_EXIT, .. } => self.end_program(id, value),
                    // The program can still define this itself.
                    Expr::Call { callee: Sym::LEAVE | Sym::QUIT, .. } => self.exits.push((id, value)),
                    _ => {}
                }
                return Ok(());
            }
        }
        if self.redirect(id, value)? || self.replace(id, value)? {
            return Ok(());
        }
        let target = self.target(value)?;
        if self.tree.stmts.len() == id.0 as usize + 1 {
            self.tree.stmts.pop();
            self.tree.stmt_spans.pop();
        } else {
            // What belongs to a `lambda` or a `:=` in the target stays where it is.
            self.tree.stmts[id.0 as usize].end = StmtId(id.0 + 1);
        }
        match (update, self.tok.kind) {
            (Some(op), _) => self.update(target, lo, op),
            (None, Kind::Colon) => self.declaration(target, lo),
            _ => self.assignment(target, lo),
        }
    }

    /// The same for `exit` and `quit`, once it is clear that the program has no function with
    /// that name.
    fn all_exits(&mut self) -> Result<()> {
        for (id, call) in std::mem::take(&mut self.exits) {
            let Expr::Call { callee, .. } = self.tree[call] else { continue };
            if !self.tree.functions.iter().any(|f| f.class.is_none() && f.name.sym == callee) {
                self.need_prelude()?;
                self.end_program(id, call);
            }
        }
        Ok(())
    }

    /// Makes a `raise` out of a call of `sys.exit`, which is nothing but another way to say it.
    fn end_program(&mut self, id: StmtId, call: ExprId) {
        if let Expr::Call { callee, .. } = &mut self.tree.exprs[call.index()] {
            *callee = Sym::SYSTEM_EXIT;
        }
        self.tree.stmts[id.0 as usize].kind = StmtKind::Raise { value: Some(call), cause: None };
    }

    /// Turns the expression that was just read into something to set.
    fn target(&mut self, id: ExprId) -> Result<Target> {
        let span = self.tree.span(id);
        match self.tree[id] {
            Expr::Name(sym) => {
                // Expressions are values, and this one is not read.
                self.tree.exprs.truncate(id.index());
                self.tree.expr_spans.truncate(id.index());
                self.name_as_target(sym, span)
            }
            Expr::Attribute { .. } | Expr::Item { .. } => Ok(Target::Place(id)),
            Expr::Tuple(items) | Expr::List(items) if items.len > 0 => self.targets(id, items),
            _ => fail("only a variable, an attribute or an item can be set with `=`", span, ""),
        }
    }

    fn name_as_target(&mut self, sym: Sym, span: Span) -> Result<Target> {
        if self.lexer.snippet(span).contains('.') {
            return unsupported("setting a variable of another file is", span);
        }
        let known = self.tree.symbols.known(self.lexer.snippet(span));
        self.hide_module(known);
        let name = Name { sym, at: span.lo };
        self.give(name)?;
        Ok(Target::Name(name))
    }

    /// The same for each part of `a, b`. The names stay where they are, but don't mean
    /// anything there.
    fn targets(&mut self, id: ExprId, items: List) -> Result<Target> {
        self.tree.exprs[id.index()] = Expr::NoneValue;
        let mut targets = vec![];
        for index in items.range() {
            let item = self.tree.items[index];
            let span = self.tree.span(item);
            let target = match self.tree[item] {
                Expr::Name(sym) => {
                    self.tree.exprs[item.index()] = Expr::NoneValue;
                    self.name_as_target(sym, span)?
                }
                Expr::Tuple(items) | Expr::List(items) if items.len > 0 => self.targets(item, items)?,
                Expr::Attribute { .. } | Expr::Item { .. } => Target::Place(item),
                Expr::Spread(inner) if let Expr::Name(sym) = self.tree[inner] => {
                    let span = self.tree.span(inner);
                    self.tree.exprs[inner.index()] = Expr::NoneValue;
                    self.tree.exprs[item.index()] = Expr::NoneValue;
                    Target::Rest(Box::new(self.name_as_target(sym, span)?))
                }
                Expr::Spread(_) => return unsupported("anything but a variable after this `*` is", span),
                _ => return fail("only a variable, an attribute or an item can be set with `=`", span, ""),
            };
            targets.push((target, span));
        }
        Ok(Target::Several(targets))
    }

    #[inline]
    fn add(&mut self, expr: Expr, lo: u32) -> ExprId {
        let index = self.tree.exprs.len();
        self.tree.exprs.push(expr);
        self.tree.expr_spans.push(Span::new(lo, self.last));
        ExprId::new(index.max(1))
    }

    /// An expression where a comma makes a tuple.
    fn expression_list(&mut self) -> Result<ExprId> {
        self.list_of(false)
    }

    /// The same. Whether a `name := value` can be in it depends on where it is.
    fn list_of(&mut self, can_set: bool) -> Result<ExprId> {
        let lo = self.tok.lo;
        let first = self.spread_or(Kind::Star, can_set)?;
        let is_spread = matches!(self.tree[first], Expr::Spread(_));
        if self.is(Kind::Comma) || is_spread && self.in_type {
            self.tuple(first, lo, can_set)
        } else if let Expr::Spread(_) = self.tree[first] {
            fail(ALONE, self.tree.span(first), "")
        } else {
            Ok(first)
        }
    }

    /// The rest of a tuple, from the comma after its first item on.
    fn tuple(&mut self, first: ExprId, lo: u32, can_set: bool) -> Result<ExprId> {
        let from = self.items.len();
        self.items.push(first);
        while self.eat(Kind::Comma) {
            let ends = [Kind::Newline, Kind::End, Kind::Semicolon, Kind::Assign, Kind::Colon];
            if ends.contains(&self.tok.kind) || matches!(self.tok.kind, Kind::CloseParen | Kind::CloseBracket) {
                break;
            }
            let is_last = self.is(Kind::Ellipsis) && self.ahead.kind == Kind::CloseBracket;
            if self.in_type && is_last && self.items.len() == from + 1 {
                // `tuple[int, ...]` has any number of them.
                self.advance();
                self.items.truncate(from);
                return Ok(self.add(Expr::Spread(first), lo));
            }
            let item = self.spread_or(Kind::Star, can_set)?;
            self.items.push(item);
        }
        let list = finish(from, &mut self.items, &mut self.tree.items);
        Ok(self.add(Expr::Tuple(list), lo))
    }

    fn expression(&mut self) -> Result<ExprId> {
        if self.has_given()
            && let Some(given) = self.given_here()
        {
            return Ok(given);
        }
        self.deeper()?;
        if self.is(Kind::Lambda) {
            let value = self.lambda()?;
            self.depth -= 1;
            return Ok(value);
        }
        let lo = self.tok.lo;
        let start = self.mark();
        let mut from = ExprId::new(self.tree.exprs.len());
        let mut value = self.operators(OR)?;
        if self.eat(Kind::If) {
            let middle = self.mark();
            let mut test = self.operators(OR)?;
            if !self.eat(Kind::Else) {
                return self.unexpected("`else`");
            }
            if self.tree.named.len() > middle.named {
                // What it sets can be read in the value, which is only written before it.
                let to = self.turn(start, middle.exprs);
                (from, value, test) = (ExprId::new(to(test).index() + 1), to(value), to(test));
            }
            let other = self.expression()?;
            self.guard((from, value), test, true);
            self.guard((ExprId::new(test.max(value).index() + 1), other), test, false);
            value = self.add(Expr::IfElse { test, then: value, other }, lo);
        }
        if self.is(Kind::Walrus) {
            return fail("`:=` needs parentheses around it here", self.span(), "");
        }
        self.depth -= 1;
        Ok(value)
    }

    /// An expression where `name := value` can stand too.
    fn named_expression(&mut self) -> Result<ExprId> {
        if !self.is(Kind::Name) || self.ahead.kind != Kind::Walrus {
            return self.expression();
        }
        let target = self.new_variable("a name")?;
        self.advance();
        let value = self.expression()?;
        let id = self.add(Expr::SetName { target, value }, target.at);
        self.tree.named.push(id);
        let around = self.open();
        self.close(around, StmtKind::Named { target, value });
        self.tree.stmt_spans[around.0 as usize].lo = target.at;
        Ok(id)
    }

    /// A value and every operator after it that binds at least as tightly as `min`.
    fn operators(&mut self, min: u8) -> Result<ExprId> {
        let lo = self.tok.lo;
        let mut left = if min <= NOT && self.is(Kind::Not) {
            self.advance();
            self.deeper()?;
            let value = self.operators(NOT)?;
            self.depth -= 1;
            self.add(Expr::Unary(UnaryOp::Not, value), lo)
        } else {
            self.unary()?
        };
        loop {
            let (level, infix) = INFIX[self.tok.kind as usize];
            if level < min {
                return Ok(left);
            }
            left = match infix {
                Infix::Binary(op) => {
                    let sign = self.advance();
                    self.catch_foreign(op, sign)?;
                    let right = self.operators(level + 1)?;
                    let format = if op == BinaryOp::Mod { self.percent(left, right, lo)? } else { None };
                    format.unwrap_or_else(|| self.add(Expr::Binary(op, left, right), lo))
                }
                Infix::Compare(_) => self.comparison(left, lo)?,
                Infix::NotIn if self.ahead.kind == Kind::In => self.comparison(left, lo)?,
                Infix::And | Infix::Or => {
                    let (word, from) = (self.tok.kind, self.items.len());
                    self.items.push(left);
                    while self.eat(word) {
                        let next = self.operators(level + 1)?;
                        self.items.push(next);
                    }
                    let last = self.items[self.items.len() - 1];
                    for index in from..self.items.len() - 1 {
                        let test = self.items[index];
                        self.guard((ExprId::new(test.index() + 1), last), test, word == Kind::And);
                    }
                    let list = finish(from, &mut self.items, &mut self.tree.items);
                    self.add(if word == Kind::And { Expr::And(list) } else { Expr::Or(list) }, lo)
                }
                Infix::NotIn | Infix::None => return Ok(left),
            };
        }
    }

    /// Notes what is only computed if `test` holds, or if it doesn't. That only matters for
    /// tests that can tell `None` apart.
    fn guard(&mut self, (from, to): (ExprId, ExprId), test: ExprId, holds: bool) {
        let tells = match self.tree[test] {
            Expr::Compare(op, ..) => {
                use CompareOp::*;
                matches!(op, Is | IsNot | Eq | Ne | In | NotIn)
            }
            Expr::Name(_)
            | Expr::Attribute { .. }
            | Expr::Item { .. }
            | Expr::And(_)
            | Expr::Or(_)
            | Expr::Unary(UnaryOp::Not, _) => true,
            Expr::Call { callee, .. } => callee == Sym::of(Builtin::IsInstance) || self.tree.has_guards,
            Expr::Method { .. } => self.tree.has_guards,
            // A pattern for a sequence or a dictionary.
            Expr::Fits { .. } => true,
            _ => false,
        };
        // What a `:=` sets is sure to be there after a test, and only there inside of this part.
        let sets = self.tree.named.last().is_some_and(|last| {
            let first = self.tree.first_of(test).min(from.index());
            last.index() >= first && self.tree.has_named_in(first, to.index() + 1)
        });
        if tells || sets {
            let from = if let Expr::Skip(to) = self.tree[from] { to } else { from };
            self.tree.guards.push(Guard { from, to, test, holds });
        }
    }

    fn comparison(&mut self, first: ExprId, lo: u32) -> Result<ExprId> {
        let from = self.links.len();
        self.links.push((CompareOp::Eq, first));
        while let Some(op) = self.compare_op() {
            let named = self.tree.named.len();
            let right = self.operators(COMPARE + 1)?;
            self.links.push((op, right));
            if self.links.len() > from + 2 && self.tree.named.len() > named {
                return unsupported("`:=` after the second part of a comparison is", self.tree.span(right));
            }
        }
        if let [_, (op, right)] = self.links[from..] {
            self.links.truncate(from);
            if op == CompareOp::Eq && self.is_main(first, right) {
                self.tree.exprs.truncate(first.index());
                self.tree.expr_spans.truncate(first.index());
                let is_run = self.file == Source::MAIN;
                return Ok(self.add(if is_run { Expr::IsMain } else { Expr::Bool(false) }, lo));
            }
            if let Some(test) = self.is_sentinel(op, first, right, lo) {
                return Ok(test);
            }
            if matches!(op, CompareOp::In | CompareOp::NotIn) && self.asks_for_own(first, right) {
                let is_in = self.add(Expr::Compare(CompareOp::In, first, right), lo);
                let is_other = op == CompareOp::NotIn;
                return Ok(if is_other { self.add(Expr::Unary(UnaryOp::Not, is_in), lo) } else { is_in });
            }
            return Ok(self.add(Expr::Compare(op, first, right), lo));
        }
        let list = finish(from, &mut self.links, &mut self.tree.links);
        Ok(self.add(Expr::Chain(list), lo))
    }

    fn compare_op(&mut self) -> Option<CompareOp> {
        let op = match INFIX[self.tok.kind as usize].1 {
            Infix::Compare(op) => op,
            Infix::NotIn if self.ahead.kind == Kind::In => {
                self.advance();
                CompareOp::NotIn
            }
            _ => return None,
        };
        self.advance();
        Some(if op == CompareOp::Is && self.eat(Kind::Not) { CompareOp::IsNot } else { op })
    }

    fn is_main(&self, left: ExprId, right: ExprId) -> bool {
        let Expr::Str(text) = self.tree[right] else { return false };
        matches!(self.tree[left], Expr::Name(Sym::DUNDER_NAME))
            && self.tree.texts[text as usize] == "__main__"
            && right.index() == left.index() + 1
    }

    /// `&&`, `||` and `x++` from other languages.
    #[inline]
    fn catch_foreign(&self, op: BinaryOp, sign: Token) -> Result<()> {
        let word = match (op, self.tok.kind) {
            (BinaryOp::And, Kind::Amp) => "and",
            (BinaryOp::Or, Kind::Bar) => "or",
            (BinaryOp::Add, Kind::Plus) if self.ahead.kind == Kind::Newline => {
                let span = Span::new(sign.lo, self.tok.hi);
                let problem = Diagnostic::new("E0102", "Python has no `++`", span, "");
                return Err(Box::new(problem.fix("add one with `+=`", vec![(span, " += 1".into())])));
            }
            _ => return Ok(()),
        };
        let span = Span::new(sign.lo, self.tok.hi);
        let title = format!("Python writes `{0}{0}` as `{word}`", op.symbol());
        let problem = Diagnostic::new("E0102", title, span, "");
        Err(Box::new(problem.fix(format!("use `{word}`"), vec![(span, word.into())])))
    }

    /// Signs and powers: `-x ** -y` means `-(x ** (-y))`.
    fn unary(&mut self) -> Result<ExprId> {
        let lo = self.tok.lo;
        let op = match self.tok.kind {
            Kind::Minus => UnaryOp::Neg,
            Kind::Plus => UnaryOp::Pos,
            Kind::Tilde => UnaryOp::Invert,
            _ => {
                let base = self.primary()?;
                if !self.eat(Kind::StarStar) {
                    return Ok(base);
                }
                self.deeper()?;
                let exponent = self.unary()?;
                self.depth -= 1;
                return Ok(self.add(Expr::Binary(BinaryOp::Pow, base, exponent), lo));
            }
        };
        self.advance();
        self.deeper()?;
        let value = self.unary()?;
        self.depth -= 1;
        Ok(self.add(Expr::Unary(op, value), lo))
    }

    fn primary(&mut self) -> Result<ExprId> {
        let start = self.tok;
        let value = match start.kind {
            Kind::Name if let Some(kept) = self.kept_call()? => kept,
            Kind::Name if let Some(operator) = self.operator_of(start.sym) => self.operator(operator)?,
            Kind::Name => {
                if start.sym.is_exception() {
                    self.need_prelude()?;
                }
                if start.sym == Sym::OPEN && self.ahead.kind == Kind::OpenParen {
                    self.library_file(Source::IO)?;
                }
                // The exceptions only need the type.
                if self.file != Source::PRELUDE
                    && let Some(Builtin::Bytes | Builtin::ByteArray) = start.sym.builtin()
                {
                    self.library_file(Source::BYTES)?;
                }
                self.advance();
                if let Some(told) = self.told(start)? {
                    return self.after(told, start.lo);
                }
                if self.is(Kind::OpenParen)
                    && self.tree.symbols.name(start.sym) == "issubclass"
                    && let Some(test) = self.is_kind(start.lo)?
                {
                    return Ok(test);
                }
                let start = if self.is(Kind::OpenParen) { self.imported_here(start)? } else { start };
                if let Some(value) = self.value_in_scope(start) {
                    return self.after(value, start.lo);
                }
                if start.sym == Sym::DUNDER_CLASS
                    && let Some(value) = self.class_around(start)?
                {
                    return self.after(value, start.lo);
                }
                if let Some(value) = self.about_module(start)? {
                    return self.after(value, start.lo);
                }
                let found = self.of_module(start)?;
                if (self.aliases.has_some() || self.in_type && !found.sym.has_meaning())
                    && let Some(value) =
                        self.behind_alias(Name { sym: found.sym, at: start.lo }, found.hi != start.hi)?
                {
                    return self.after(value, start.lo);
                }
                let sym = match () {
                    _ if found.hi != start.hi && self.in_type => self.sentinel_type(found.sym),
                    _ if found.hi != start.hi => found.sym,
                    _ if self.in_type && !self.is(Kind::OpenParen) => self.name_in_type(start.sym),
                    _ => self.meaning(start.sym),
                };
                let sym = match self.asked_enum(self.helper(sym))? {
                    Some(_) if self.is(Kind::OpenParen) => {
                        let span = Span::new(start.lo, self.last);
                        let problem = Diagnostic::unsupported("making an enum with a call here is", span);
                        let help =
                            "write `Color = Enum(\"Color\", \"RED GREEN\")` on a line of its own, outside of functions";
                        return Err(Box::new(problem.help(help)));
                    }
                    Some(class) => class,
                    None => self.of_function(sym),
                };
                let kind = self.tok.kind;
                match kind {
                    Kind::OpenParen if found.hi == start.hi && self.is_map(start) => self.mapped(start)?,
                    Kind::OpenParen if sym == Sym::EVAL => self.eval(start)?,
                    Kind::OpenParen if sym == Sym::GLOBALS => self.globals(start)?,
                    Kind::OpenParen if sym == Sym::LOCALS => self.local_names(start)?,
                    Kind::OpenParen if sym == Sym::VARS && self.ahead.kind == Kind::CloseParen => {
                        self.local_names(start)?
                    }
                    Kind::OpenParen if sym == Sym::VARS => self.vars(start)?,
                    Kind::OpenParen if sym == Sym::DIR => self.dir(start)?,
                    Kind::OpenParen if sym == Sym::COMPILE => self.compile(start)?,
                    Kind::OpenParen if sym == Sym::BREAKPOINT => {
                        let file = self.source.module("pdb").expect("it is a part of the library");
                        self.library_file(file)?;
                        let sym = self.of_library(file, "_breakpoint");
                        self.call(Token { sym, ..start })?
                    }
                    Kind::OpenParen => self.call(Token { sym, ..start })?,
                    Kind::Dot if sym == Sym::of(Builtin::Dict) && self.lexer.text(self.ahead) == "fromkeys" => {
                        self.dict_from_keys(start)?
                    }
                    Kind::Dot
                        if self.is_library_class(sym, "frozendict") && self.lexer.text(self.ahead) == "fromkeys" =>
                    {
                        let items = self.dict_from_keys(start)?;
                        let callee = self.of_library(Source::FUNCTIONS, "_frozen_dict");
                        self.call_with(callee, &[items], start.lo)
                    }
                    Kind::Dot if self.lexer.text(self.ahead) == "fromkeys" && self.is_made_from_keys(sym) => {
                        let items = self.dict_from_keys(start)?;
                        self.call_with(sym, &[items], start.lo)
                    }
                    Kind::Dot if let Some(builtin) = self.makes_as_base(sym) => {
                        let value = self.made_as_base(start, builtin)?;
                        self.call_with(sym, &[value], start.lo)
                    }
                    kind if sym == Sym::DUNDER_NAME && kind != Kind::EqEq => {
                        self.about_file(self.file, sym, start.lo)?
                    }
                    _ if sym == Sym::DUNDER_PLACE && self.in_library => {
                        self.note_lines();
                        self.add(Expr::Place, start.lo)
                    }
                    kind if matches!(sym, Sym::DUNDER_FILE | Sym::DUNDER_DOC) && kind != Kind::Assign => {
                        self.about_file(self.file, sym, start.lo)?
                    }
                    _ if self.in_type && self.helper(start.sym) == Some(Helper::Nothing) => {
                        self.add(Expr::NoneValue, start.lo)
                    }
                    _ if sym == Sym::ELLIPSIS => self.ellipsis(start.lo)?,
                    _ => self.add(Expr::Name(sym), start.lo),
                }
            }
            Kind::Int => {
                let value = self.lexer.int_value(start);
                self.advance();
                let value = value.map_or_else(
                    || {
                        self.tree.texts.push(self.lexer.text(start).replace('_', "").into());
                        Expr::HugeInt(self.tree.texts.len() as u32 - 1)
                    },
                    Expr::Int,
                );
                self.add(value, start.lo)
            }
            Kind::Float => {
                let value = self.lexer.float_value(start);
                let is_imaginary = self.lexer.is_imaginary(start);
                self.advance();
                if is_imaginary { self.imaginary(value, start.lo)? } else { self.add(Expr::Float(value), start.lo) }
            }
            Kind::Str if self.in_type => self.quoted_type()?,
            Kind::Str | Kind::Format => self.string()?,
            Kind::Template => self.template()?,
            Kind::Bytes => self.bytes()?,
            Kind::True | Kind::False => {
                self.advance();
                self.add(Expr::Bool(start.kind == Kind::True), start.lo)
            }
            Kind::NoneValue => {
                self.advance();
                self.add(Expr::NoneValue, start.lo)
            }
            Kind::OpenParen => self.parenthesized()?,
            Kind::Await => return self.awaited(),
            Kind::OpenBracket => self.list()?,
            Kind::OpenBrace => self.braces()?,
            Kind::Ellipsis => self.any_params()?,
            _ => return self.unexpected("a value"),
        };
        self.after(value, start.lo)
    }

    /// Whatever can follow a value: `.name`, `.name(...)` and `[index]`.
    fn after(&mut self, mut value: ExprId, lo: u32) -> Result<ExprId> {
        loop {
            match self.tok.kind {
                Kind::Dot => {
                    self.advance();
                    let name = self.name("the name of an attribute")?.sym;
                    // Before the user's code, private names have a meaning of their own.
                    let name = match self.in_library {
                        true => self.private(name),
                        false if self.in_tests && self.is(Kind::OpenParen) => self.method_in_tests(value, name)?,
                        false => name,
                    };
                    if let Some(what) = Detail::named(name)
                        && let Some(of) = self.about_type(value, what, lo)
                    {
                        value = of;
                        continue;
                    }
                    if self.tree.has_proxies
                        && [Sym::DUNDER_CLASS, Sym::DUNDER_DICT].contains(&name)
                        && !self.in_library
                    {
                        let what = "`__class__` and `__dict__` in a program with `weakref.proxy` are";
                        return unsupported(what, Span::new(lo, self.last));
                    }
                    let is_called = self.is(Kind::OpenParen) && name != Sym::DUNDER_CLASS;
                    // `self.__class__(...)` calls a value, and not a method.
                    value = if is_called {
                        if (self.has_hooks || self.can_be_proxy(value) || self.can_be_enum(value)) && !self.in_library {
                            self.add_slot(value);
                        }
                        let args = match name {
                            Sym::EXIT | Sym::ASYNC_EXIT => self.exit_arguments(value)?,
                            _ => {
                                let builtin = (self.tree.symbols.name(name) == "sort").then_some(Builtin::Sorted);
                                self.arguments(Some(value), builtin)?
                            }
                        };
                        if library::is_in_bytes(self.tree.symbols.name(name)) {
                            self.library_file(Source::BYTES)?;
                        }
                        let format = match self.tree.symbols.name(name) {
                            "__init_subclass__" => self.init_subclass_of_object(value, args, lo)?,
                            "format" => self.format_call(args, lo)?,
                            "format_map" => self.format_map(args, lo)?,
                            _ => None,
                        };
                        format.unwrap_or_else(|| self.add(Expr::Method { name, args }, lo))
                    } else if name == Sym::DUNDER_CLASS {
                        self.call_with(Sym::TYPE, &[value], lo)
                    } else if name == Sym::DUNDER_DICT && !self.in_library {
                        self.attributes(value, lo)?
                    } else {
                        if self.can_be_proxy(value) {
                            self.add_slot(value);
                        }
                        self.add(Expr::Attribute { object: value, name }, lo)
                    };
                }
                Kind::OpenBracket => {
                    if let Some(ty) = self.annotated(value)? {
                        value = ty;
                        continue;
                    }
                    self.advance();
                    let is_type = self.in_type || self.takes_types(value);
                    let is_literal = self.is_literal(value);
                    let outer = std::mem::replace(&mut self.in_type, is_type && !is_literal);
                    let index = self.index()?;
                    self.in_type = outer;
                    self.expect(Kind::CloseBracket)?;
                    value = match self.in_type {
                        true if is_literal => self.literal_type(value, index, lo),
                        true => self.item_in_type(value, index, lo),
                        false => {
                            let item = self.add(Expr::Item { object: value, index }, lo);
                            self.note_class_item(item, value);
                            item
                        }
                    };
                }
                Kind::OpenParen => {
                    let args = self.arguments(Some(value), None)?;
                    let callee = value;
                    value = self.add(Expr::Apply(args), lo);
                    if self.takes_types(callee) {
                        self.tree.call_with_types(value);
                    }
                }
                _ => return Ok(value),
            }
        }
    }

    /// What stands between the brackets of `value[...]`.
    fn index(&mut self) -> Result<ExprId> {
        let lo = self.tok.lo;
        let first = if self.is(Kind::Colon) { None } else { Some(self.list_of(true)?) };
        if !self.is(Kind::Colon) {
            return Ok(first.expect("only a colon can come first"));
        }
        if let Some(Expr::Tuple(before)) = first.map(|first| self.tree[first]) {
            return self.several_slices(before, lo);
        }
        let bounds = self.bounds(first)?;
        if self.is(Kind::Comma) {
            let first = self.slice_object(bounds, lo)?;
            return self.slices_after(vec![first], lo);
        }
        let from = self.items.len();
        for bound in bounds {
            let bound = bound.unwrap_or_else(|| self.add(Expr::NoneValue, lo));
            self.items.push(bound);
        }
        let list = finish(from, &mut self.items, &mut self.tree.items);
        Ok(self.add(Expr::Slice(list), lo))
    }

    /// The rest of a slice, from the first colon on.
    fn bounds(&mut self, first: Option<ExprId>) -> Result<[Option<ExprId>; 3]> {
        let mut bounds = [first, None, None];
        for bound in &mut bounds[1..] {
            if self.eat(Kind::Colon) && !matches!(self.tok.kind, Kind::Colon | Kind::CloseBracket | Kind::Comma) {
                *bound = Some(self.expression()?);
            }
        }
        Ok(bounds)
    }

    /// Where the tree ends right now. Later, everything after that can change its order.
    fn mark(&self) -> Start {
        Start {
            exprs: self.tree.exprs.len(),
            items: self.tree.items.len(),
            args: self.tree.args.len(),
            links: self.tree.links.len(),
            guards: self.tree.guards.len(),
            functions: self.tree.functions.len(),
            stmts: self.tree.stmts.len(),
            named: self.tree.named.len(),
        }
    }

    /// `[a, b, c]`, or a comprehension.
    fn list(&mut self) -> Result<ExprId> {
        let lo = self.advance().lo;
        if let Some(list) = self.kept_comprehension(lo, Gives::List)? {
            return Ok(list);
        }
        let (from, start) = (self.items.len(), self.mark());
        while !self.is(Kind::CloseBracket) {
            let item = self.spread_or(Kind::Star, true)?;
            if self.items.len() == from && matches!(self.tok.kind, Kind::For | Kind::Async) {
                let list = self.comprehension(lo, start, item, Gives::List)?;
                self.expect(Kind::CloseBracket)?;
                self.tree.expr_spans[list.index()].hi = self.last;
                return Ok(list);
            }
            self.items.push(item);
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseBracket)?;
        let list = finish(from, &mut self.items, &mut self.tree.items);
        Ok(self.add(Expr::List(list), lo))
    }

    /// An expression, or `*items` with the right number of stars.
    fn spread_or(&mut self, star: Kind, can_set: bool) -> Result<ExprId> {
        if !self.is(star) {
            return if can_set { self.named_expression() } else { self.expression() };
        }
        let lo = self.advance().lo;
        let items = self.expression()?;
        Ok(self.add(Expr::Spread(items), lo))
    }

    /// `{a: b, c: d}` or `{a, b, c}`, or a comprehension.
    fn braces(&mut self) -> Result<ExprId> {
        let lo = self.advance().lo;
        if let Some(items) = self.kept_comprehension(lo, Gives::Set)? {
            return Ok(items);
        }
        let (from, start) = (self.items.len(), self.mark());
        let mut is_dict = self.is(Kind::CloseBrace);
        while !self.is(Kind::CloseBrace) {
            let is_first = self.items.len() == from;
            if is_first {
                is_dict = self.is(Kind::StarStar);
            }
            let mut item = self.spread_or(if is_dict { Kind::StarStar } else { Kind::Star }, true)?;
            if is_first {
                is_dict |= self.is(Kind::Colon);
            }
            let mut value = None;
            if is_dict && matches!(self.tree[item], Expr::Spread(_)) {
                value = Some(item);
            } else if is_dict {
                self.expect(Kind::Colon)?;
                value = Some(self.expression()?);
            }
            if is_first && matches!(self.tok.kind, Kind::For | Kind::Async) {
                if let Some(value) = value.filter(|&value| value != item) {
                    self.items.extend([item, value]);
                    let pair = finish(from, &mut self.items, &mut self.tree.items);
                    item = self.add(Expr::Tuple(pair), self.tree.span(item).lo);
                }
                let gives = if is_dict { Gives::Dict } else { Gives::Set };
                let map = self.comprehension(lo, start, item, gives)?;
                self.expect(Kind::CloseBrace)?;
                self.tree.expr_spans[map.index()].hi = self.last;
                return Ok(map);
            }
            self.items.push(item);
            self.items.extend(value);
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseBrace)?;
        let items = finish(from, &mut self.items, &mut self.tree.items);
        Ok(self.add(if is_dict { Expr::Dict(items) } else { Expr::Set(items) }, lo))
    }

    /// The part of a comprehension after its item. Python writes the item first and computes
    /// it last, so in the end the expressions change places.
    fn comprehension(&mut self, lo: u32, start: Start, item: ExprId, gives: Gives) -> Result<ExprId> {
        if let Gives::Each(_) = gives {
            self.no_caller_after(lo)?;
        }
        let (middle, mut parts) = (self.tree.exprs.len(), vec![]);
        let (sees, mut first) = (self.sees_scope, None);
        while matches!(self.tok.kind, Kind::For | Kind::Async) {
            let is_async = self.starts_async_part()?;
            self.expect(Kind::For)?;
            if self.is(Kind::Name) && self.files[self.file].modules.contains_key(&self.tok.sym) {
                return unsupported("the name of an imported module for something else in here is", self.span());
            }
            let outer = std::mem::replace(&mut self.goes_over, true);
            let found = self.loop_target();
            self.goes_over = outer;
            let (target, names) = found?;
            self.expect(Kind::In)?;
            let named = self.tree.named.len();
            let start_of_items = self.tok.lo;
            let mut items = self.operators(OR)?;
            if is_async {
                items = self.async_items(items, start_of_items);
            }
            first.get_or_insert(Span::new(start_of_items, self.last));
            self.sees_scope = false;
            if let Some(&set) = self.tree.named.get(named) {
                return fail("a comprehension can't have a `:=` in what it goes over", self.tree.span(set), "");
            }
            let each = self.add(Expr::Each { target, items }, target.at);
            self.bind(names, each);
            let (from, lo) = (self.items.len(), self.ahead.lo);
            while self.eat(Kind::If) {
                let test = self.operators(OR)?;
                for index in from..self.items.len() {
                    self.guard((ExprId::new(self.items[index].index() + 1), test), self.items[index], true);
                }
                self.items.push(test);
            }
            let test = match self.items.len() - from {
                0 | 1 => self.items.drain(from..).next(),
                _ => {
                    let list = finish(from, &mut self.items, &mut self.tree.items);
                    Some(self.add(Expr::And(list), lo))
                }
            };
            parts.push((each, test));
        }
        self.sees_scope = sees;
        if let Some(first) = first.filter(|_| sees) {
            self.check_scope(Span::new(lo, self.last), first)?;
        }
        // Everything after a test is only computed if it holds.
        for (index, &(_, test)) in parts.iter().enumerate() {
            let Some(test) = test else { continue };
            self.guard((ExprId::new(start.exprs), item), test, true);
            if index + 1 < parts.len() {
                self.guard((ExprId::new(test.index() + 1), ExprId::new(self.tree.exprs.len() - 1)), test, true);
            }
        }
        if self.tree.named.len() > start.named {
            // It may not have a single round.
            let (from, each) = (ExprId::new(parts[0].0.index() + 1), parts[0].0);
            self.tree.guards.push(Guard { from, to: item, test: each, holds: true });
        }
        for &set in &self.tree.named[start.named..] {
            let (target, _) = self.tree.named_by(set);
            let is_same = |expr: &Expr| match *expr {
                Expr::Each { target: other, .. } | Expr::Bind { target: other, .. } => other.sym == target.sym,
                _ => false,
            };
            if self.tree.exprs[middle..].iter().any(is_same) {
                let title = format!("`:=` can't set `{}`, which this comprehension goes over", self.tree.name(target));
                return fail(title, self.tree.name_span(target), "");
            }
        }
        let first = first.expect("there is at least one `for`");
        self.check_pauses(start.exprs..self.tree.exprs.len(), first, gives)?;
        let to = self.turn(start, middle);
        let mut value = to(item);
        if let Expr::Spread(items) = self.tree[value] {
            value = self.each_inside(value, items, matches!(gives, Gives::Dict));
        }
        for (index, (each, test)) in parts.into_iter().enumerate().rev() {
            let gives = if index == 0 { gives } else { Gives::Inner };
            value = self.add(Expr::Comprehension { gives, each: to(each), test: test.map(&to), item: value }, lo);
        }
        Ok(value)
    }

    /// Puts the expressions since `start` behind those since `middle`. Returns where each one is now.
    fn turn(&mut self, start: Start, middle: usize) -> impl Fn(ExprId) -> ExprId + use<'a> {
        let tree = &mut self.tree;
        let (before, after) = (middle - start.exprs, tree.exprs.len() - middle);
        let to = move |id: ExprId| match id.index() {
            index if index >= middle => ExprId::new(index - before),
            index if index >= start.exprs => ExprId::new(index + after),
            _ => id,
        };
        tree.exprs[start.exprs..].rotate_left(before);
        tree.expr_spans[start.exprs..].rotate_left(before);
        tree.exprs[start.exprs..].iter_mut().for_each(|expr| *expr = expr.moved(to));
        tree.items[start.items..].iter_mut().for_each(|id| *id = to(*id));
        tree.args[start.args..].iter_mut().for_each(|arg| arg.value = to(arg.value));
        tree.links[start.links..].iter_mut().for_each(|link| link.1 = to(link.1));
        for function in &mut tree.functions[start.functions..] {
            let last = to(ExprId::new(function.exprs.1 as usize - 1)).index() as u32;
            function.exprs = (to(ExprId::new(function.exprs.0 as usize)).index() as u32, last + 1);
            for param in &mut tree.params[function.params.range()] {
                param.default = param.default.map(to);
            }
        }
        for stmt in &mut tree.stmts[start.stmts..] {
            stmt.kind = stmt.kind.moved(to, |at| at);
        }
        tree.named[start.named..].iter_mut().for_each(|id| *id = to(*id));
        tree.named[start.named..].sort_unstable();
        for guard in &mut tree.guards[start.guards..] {
            *guard = Guard { from: to(guard.from), to: to(guard.to), test: to(guard.test), ..*guard };
        }
        // Those from before `start` stay where they are.
        tree.given_types.iter_mut().for_each(|given| *given = (to(given.0), to(given.1)));
        self.aliases_as_values.iter_mut().for_each(|used| used.moved(to));
        to
    }

    /// Gives names to the parts of an item.
    fn bind(&mut self, names: Vec<(Target, Span)>, of: ExprId) {
        let parts: Vec<Expr> = (0..names.len()).map(|index| part_for(&names, index, of)).collect();
        for ((target, span), part) in names.into_iter().zip(parts) {
            let value = self.add(part, span.lo);
            self.tree.expr_spans[value.index()] = span;
            let target = if let Target::Rest(target) = target { *target } else { target };
            match target {
                Target::Several(names) => self.bind(names, value),
                Target::Name(target) => {
                    let id = self.add(Expr::Bind { target, value }, span.lo);
                    self.tree.expr_spans[id.index()] = span;
                }
                Target::Place(_) | Target::Rest(_) => unreachable!("only names were read"),
            }
        }
    }

    /// One or more strings side by side. They are one string.
    fn string(&mut self) -> Result<ExprId> {
        let (lo, from) = (self.tok.lo, self.items.len());
        let mut text = Cow::Borrowed("");
        loop {
            match self.tok.kind {
                Kind::Str => {
                    let more = self.lexer.text_value(self.tok)?;
                    self.advance();
                    append(&mut text, more);
                }
                Kind::Bytes => {
                    let title = "text and bytes can't be one string";
                    let span = Span::new(lo, self.last);
                    return Err(Box::new(Diagnostic::new("E0101", title, self.span(), "").also(span, "text")));
                }
                Kind::Template => return Err(self.mixed_with_template(self.span())),
                Kind::Format => {
                    self.advance();
                    self.pieces(&mut text, Kind::FormatEnd)?;
                    self.advance();
                }
                _ => break,
            }
        }
        Ok(self.joined(from, text, lo))
    }

    /// Bytes that are written out.
    fn bytes(&mut self) -> Result<ExprId> {
        self.library_file(Source::BYTES)?;
        let (lo, mut all) = (self.tok.lo, Cow::Borrowed(""));
        while self.is(Kind::Bytes) {
            let more = self.lexer.bytes_value(self.tok)?;
            self.advance();
            append(&mut all, more);
        }
        if self.is(Kind::Template) {
            return Err(self.mixed_with_template(self.span()));
        }
        if matches!(self.tok.kind, Kind::Str | Kind::Format) {
            let title = "text and bytes can't be one string";
            return Err(Box::new(
                Diagnostic::new("E0101", title, self.span(), "").also(Span::new(lo, self.last), "bytes"),
            ));
        }
        self.tree.texts.push(all);
        Ok(self.add(Expr::Bytes(self.tree.texts.len() as u32 - 1), lo))
    }

    /// The pieces of an f-string or of a format up to `end`. The text after the last value
    /// stays in `text`.
    fn pieces(&mut self, text: &mut Cow<'a, str>, end: Kind) -> Result<()> {
        while !self.is(end) {
            if self.is(Kind::Piece) {
                let more = self.lexer.piece_value(self.tok)?;
                self.advance();
                append(text, more);
                continue;
            }
            // The text before belongs to the time before the value.
            if !text.is_empty() {
                let piece = self.text(std::mem::take(text), self.tok.lo);
                self.items.push(piece);
            }
            let shown = self.shown()?;
            if let Some(source) = shown.source {
                let piece = self.text(Cow::Borrowed(source), shown.lo);
                self.items.push(piece);
            }
            let Shown { value, how, format, lo, .. } = shown;
            let shown = self.add(Expr::Show { value, how, format }, lo);
            self.items.push(shown);
        }
        Ok(())
    }

    /// What is between braces, and the braces.
    fn shown(&mut self) -> Result<Shown<'a>> {
        self.deeper()?;
        let open = self.expect(Kind::OpenBrace)?;
        if matches!(self.tok.kind, Kind::CloseBrace | Kind::Colon | Kind::Conversion) {
            return self.unexpected("a value");
        }
        let value = self.expression_list()?;
        let expression = self.lexer.snippet(Span::new(open.hi, self.tok.lo));
        let mut source = None;
        if self.is(Kind::Assign) {
            source = Some(self.lexer.snippet(Span::new(open.hi, self.ahead.lo)));
            self.advance();
        }
        let mut how = Conversion::None;
        if self.is(Kind::Conversion) {
            how = match self.lexer.text(self.tok) {
                "!r" => Conversion::Repr,
                "!a" => Conversion::Ascii,
                _ => Conversion::Str,
            };
            self.advance();
        }
        let mut format = None;
        if self.is(Kind::Colon) {
            let (lo, from) = (self.advance().lo, self.items.len());
            let mut last = Cow::Borrowed("");
            self.pieces(&mut last, Kind::CloseBrace)?;
            let whole = self.joined(from, last, lo);
            self.has_any |= !Source::is_library(self.file) && self.tree.may_be_text(whole);
            format = Some(whole);
        } else if source.is_some() && how == Conversion::None {
            how = Conversion::Repr;
        }
        self.expect(Kind::CloseBrace)?;
        self.depth -= 1;
        Ok(Shown { value, expression, source, how, format, lo: open.lo })
    }

    fn text(&mut self, text: Cow<'a, str>, lo: u32) -> ExprId {
        self.tree.texts.push(text);
        self.add(Expr::Str(self.tree.texts.len() as u32 - 1), lo)
    }

    /// Makes one string of the pieces above `from`, and of the text after them.
    fn joined(&mut self, from: usize, last: Cow<'a, str>, lo: u32) -> ExprId {
        if self.items.len() == from {
            return self.text(last, lo);
        }
        if !last.is_empty() {
            let piece = self.text(last, lo);
            self.items.push(piece);
        }
        let list = finish(from, &mut self.items, &mut self.tree.items);
        self.add(Expr::Join(list), lo)
    }

    /// Whether a value can be one of `weakref.proxy`. The object of a method can't.
    fn can_be_proxy(&self, value: ExprId) -> bool {
        let is_self = |sym: Sym| self.tree.symbols.name(sym) == "self";
        self.tree.has_proxies
            && !self.in_library
            && !self.in_type
            && !matches!(self.tree[value], Expr::Name(sym) if is_self(sym))
    }

    /// Whether this can be an enum whose members can be called, as in `Op.ADD(1, 2)`.
    fn can_be_enum(&self, value: ExprId) -> bool {
        self.calls_members && matches!(self.tree[value], Expr::Name(_))
    }

    /// Leaves a place after an object, for a call that the checker needs there.
    fn add_slot(&mut self, object: ExprId) {
        let span = self.tree.span(object);
        let slot = self.add(Expr::Skip(ExprId::new(object.index() + 2)), span.lo);
        if self.tree.has_proxies {
            self.tree.expr_spans[slot.index()] = span;
        }
    }

    fn call(&mut self, mut callee: Token) -> Result<ExprId> {
        match self.helper(callee.sym) {
            Some(Helper::Cast) => return self.cast(callee.lo),
            Some(Helper::AssertType) => return self.assert_type(callee.lo),
            Some(Helper::Update) => return self.updated_wrapper(callee.lo),
            Some(helper @ (Helper::NewNamedTuple | Helper::NewData)) => {
                let name = if helper == Helper::NewData { "make_dataclass" } else { "namedtuple" };
                let span = Span::new(callee.lo, callee.hi);
                let problem = Diagnostic::unsupported(&format!("calling `{name}` inside other code is"), span);
                let way = format!("at the start of a line, write `Name = {name}(\"Name\", ...)`");
                return Err(Box::new(problem.help(way)));
            }
            Some(Helper::AssertNever) => {
                self.library_file(Source::FUNCTIONS)?;
                callee.sym = self.of_library(Source::FUNCTIONS, "_assert_never");
            }
            _ => {}
        }
        if let Some(asked @ (Helper::Fields | Helper::IsData)) = self.helper(callee.sym) {
            let args = self.arguments(None, None)?;
            return self.ask_data(asked, args, callee.lo);
        }
        if let Some(put) = self.puts_arguments(callee.sym) {
            return self.filled_space(callee, put);
        }
        if let Some(option) = self.makes_option(callee)? {
            return Ok(option);
        }
        let first = self.items.len();
        let partial = self.partial_of(callee.sym);
        if let Some(partial) = partial {
            callee.sym = self.callee_of(partial);
        }
        let mut args = self.arguments(None, callee.sym.builtin())?;
        if let Some(partial) = partial {
            args = self.with_saved(partial, args, callee.lo)?;
        } else if let Some(whole) = self.call_of_partial(callee, args)? {
            (callee, args) = whole;
        }
        if self.items.len() > first && self.items.len() - first < args.len as usize {
            // Only one can come without a name, which the checker says.
            self.items.truncate(first);
        } else if self.items.len() > first {
            return Ok(self.dict_of_names(first, args, callee.lo));
        }
        if callee.sym == Sym::of(Builtin::Callable)
            && let [Arg { value, name: None }] = self.tree.args[args.range()]
            && !matches!(self.tree[value], Expr::Spread(_))
        {
            let class = self.add(Expr::Name(callee.sym), callee.lo);
            return Ok(self.call_with(Sym::of(Builtin::IsInstance), &[value, class], callee.lo));
        }
        if callee.sym == Sym::of(Builtin::IsInstance)
            && let [_, Arg { value: classes, .. }] = self.tree.args[args.range()]
        {
            let has_none = self.name_tested(classes)?;
            if let Some(test) = self.none_or_instance(args, has_none, callee.lo)? {
                return Ok(test);
            }
            self.any_of(classes);
        }
        if callee.sym == Sym::of(Builtin::Zip) {
            let call = self.zip_of_rows(callee, args)?;
            if let Some(call) = if call.is_none() { self.strict_zip(callee, args)? } else { call } {
                return Ok(self.add(call, callee.lo));
            }
        }
        if callee.sym == Sym::of(Builtin::Super) {
            args = self.short_super(args);
        }
        (callee, args) = self.traced_call(callee, args)?;
        args = self.timed_call(callee, args)?;
        args = self.warned_call(callee, args)?;
        args = self.weak_call(callee, args)?;
        args = self.redirected_call(callee, args)?;
        let callee = self.opened_call(callee, args)?;
        let function = self.packed_call(callee, args)?;
        if args.len > 0
            && !self.in_library
            && let Some(only_data) = self.replaces(callee.sym)
            && self.tree.args[args.start as usize].name.is_none()
        {
            let call = self.add(Expr::Method { name: Sym::REPLACED, args }, callee.lo);
            if only_data {
                self.tree.only_data.insert(call);
            }
            return Ok(call);
        }
        Ok(self.add(Expr::Call { callee: function, args }, callee.lo))
    }

    /// A type among values. Nobody computes it.
    fn type_as_argument(&mut self) -> Result<ExprId> {
        let skip = self.add(Expr::Skip(ExprId::PLACEHOLDER), self.tok.lo);
        let ty = self.annotation()?;
        let end = self.add(Expr::NoneValue, self.last);
        self.tree.exprs[skip.index()] = Expr::Skip(end);
        Ok(ty)
    }

    /// `assert_type(value, int)`, which is the value.
    fn assert_type(&mut self, lo: u32) -> Result<ExprId> {
        self.expect(Kind::OpenParen)?;
        let value = self.expression()?;
        self.expect(Kind::Comma)?;
        let ty = self.type_as_argument()?;
        self.eat(Kind::Comma);
        self.expect(Kind::CloseParen)?;
        Ok(self.call_with(Sym::of(Builtin::AssertType), &[value, ty], lo))
    }

    /// `cast(int, value)`, with a type and what has it.
    fn cast(&mut self, lo: u32) -> Result<ExprId> {
        self.expect(Kind::OpenParen)?;
        let ty = self.type_as_argument()?;
        self.expect(Kind::Comma)?;
        let value = self.expression()?;
        self.eat(Kind::Comma);
        self.expect(Kind::CloseParen)?;
        Ok(self.call_with(Sym::of(Builtin::Cast), &[ty, value], lo))
    }

    /// `dict(a=1)` is `{"a": 1}`, `dict(d, a=1)` is `{**d, "a": 1}`, and `dict(**d)` is `{**d}`.
    fn dict_of_names(&mut self, first: usize, args: List, lo: u32) -> ExprId {
        let mut keys = self.items.split_off(first).into_iter();
        for arg in &self.tree.args[args.range()] {
            let key = keys.next().expect("there is one for each");
            self.items.extend([key, if let Expr::Spread(_) = self.tree[key] { key } else { arg.value }]);
        }
        let entries = finish(first, &mut self.items, &mut self.tree.items);
        self.add(Expr::Dict(entries), lo)
    }

    /// `isinstance(x, A | B)` means the same as `isinstance(x, (A, B))`.
    fn any_of(&mut self, classes: ExprId) {
        let (mut all, mut pairs, mut open) = (vec![], vec![], classes);
        while let Expr::Binary(BinaryOp::Or, left, right) = self.tree[open] {
            if !matches!(self.tree[right], Expr::Name(_)) {
                return;
            }
            all.push(right);
            pairs.push(open);
            open = left;
        }
        if pairs.is_empty() || !matches!(self.tree[open], Expr::Name(_)) {
            return;
        }
        all.push(open);
        all.reverse();
        // What follows is the next name, or the whole.
        for pair in &pairs[1..] {
            self.tree.exprs[pair.index()] = Expr::Skip(ExprId::new(pair.index() + 1));
        }
        let start = self.tree.items.len() as u32;
        self.tree.items.extend(&all);
        self.tree.exprs[classes.index()] = Expr::Tuple(List { start, len: all.len() as u32 });
    }

    /// `max(a, b, key=len)` goes over the arguments like over the items of a list.
    fn one_of_several(&mut self, from: usize, count: usize) -> ExprId {
        let start = self.tree.items.len() as u32;
        self.tree.items.extend(self.args.drain(from..from + count).map(|arg| arg.value));
        let items = List { start, len: count as u32 };
        let lo = self.tree.span(self.tree.items[start as usize]).lo;
        let list = self.add(Expr::List(items), lo);
        self.args.insert(from, Arg { name: None, value: list });
        list
    }

    /// The arguments of a call in parentheses. A method gets its object as the first one.
    /// With `has_key`, a function in `key` is computed for each item of the first one.
    fn arguments(&mut self, object: Option<ExprId>, callee: Option<Builtin>) -> Result<List> {
        let has_key = matches!(callee, Some(Builtin::Sorted | Builtin::Min | Builtin::Max));
        self.advance();
        let from = self.args.len();
        self.args.extend(object.map(|value| Arg { name: None, value }));
        while !self.is(Kind::CloseParen) {
            let mut name = None;
            if self.is(Kind::StarStar) {
                name = Some(Name { sym: Sym::OTHERS, at: self.advance().lo });
            } else if self.ahead.kind == Kind::Assign && self.tok.kind as usize <= Kind::Name as usize {
                let written = self.name("an argument name")?;
                name = Some(written);
                self.advance();
                if callee == Some(Builtin::Dict) {
                    if self.args[from..].iter().any(|arg| arg.name.is_some_and(|name| name.sym == written.sym)) {
                        let title = format!("`{}` is given twice", self.tree.name(written));
                        return fail(&title, self.tree.name_span(written), "");
                    }
                    let key = self.text(Cow::Owned(self.tree.name(written).to_string()), written.at);
                    self.items.push(key);
                }
            }
            if has_key
                && name.is_some_and(|name| self.tree.name(name) == "key")
                && self.is(Kind::NoneValue)
                && matches!(self.ahead.kind, Kind::Comma | Kind::CloseParen)
            {
                // The same as without one.
                self.advance();
                if !self.eat(Kind::Comma) {
                    break;
                }
                continue;
            }
            if let (Some(name), [first, more @ ..]) = (name, &self.args[from..])
                && has_key
                && self.tree.name(name) == "key"
                && let several = 1 + more.iter().take_while(|arg| arg.name.is_none()).count()
                && (several == 1 || !matches!(callee, Some(Builtin::Sorted)))
            {
                let first = if several == 1 { first.value } else { self.one_of_several(from, several) };
                let value = self.key(first)?;
                self.args.push(Arg { name: Some(name), value });
                if !self.eat(Kind::Comma) {
                    break;
                }
                continue;
            }
            let (lo, start) = (self.tok.lo, self.mark());
            let kept = if name.is_none() { self.kept_argument()? } else { None };
            let mut value = match kept {
                Some(kept) => kept,
                None if name.is_none() => self.spread_or(Kind::Star, true)?,
                None => self.expression()?,
            };
            if matches!(self.tok.kind, Kind::For | Kind::Async) {
                if name.is_some() || self.args.len() > from + object.is_some() as usize {
                    return fail(
                        "a generator next to other arguments needs its own parentheses",
                        self.tree.span(value),
                        "",
                    );
                }
                value = self.comprehension(lo, start, value, Gives::Each(Way::Generator))?;
            }
            if name.is_none() && self.args[from..].last().is_some_and(|a| a.name.is_some()) {
                if matches!(self.tree[value], Expr::Spread(_)) {
                    return unsupported("`*` after a named argument is", self.tree.span(value));
                }
                return fail("an argument without a name can't follow a named one", self.tree.span(value), "");
            }
            let before = self.args[from..].last().filter(|arg| arg.name.is_none()).map(|arg| arg.value);
            let is_passed = name.is_some_and(|name| name.sym == Sym::OTHERS) && self.passes_on(before, value);
            if !is_passed {
                self.args.push(Arg { name, value });
            }
            let has_more = self.eat(Kind::Comma) && !self.is(Kind::CloseParen);
            let is_whole = name.is_none_or(|name| name.sym == Sym::OTHERS);
            if callee == Some(Builtin::Dict) && is_whole && (has_more || name.is_some()) {
                if name.is_some() && (has_more || self.args.len() > from + 1) {
                    return unsupported("`**` next to other arguments of `dict` is", self.tree.span(value));
                }
                let whole = self.add(Expr::Spread(value), self.tree.span(value).lo);
                self.items.push(whole);
            }
            if !has_more {
                break;
            }
        }
        self.expect(Kind::CloseParen)?;
        Ok(finish(from, &mut self.args, &mut self.tree.args))
    }

    fn parenthesized(&mut self) -> Result<ExprId> {
        let lo = self.advance().lo;
        if self.is(Kind::CloseParen) {
            self.advance();
            return Ok(self.add(Expr::Tuple(List::default()), lo));
        }
        if self.is(Kind::Yield) {
            let value = self.yielded()?;
            self.expect(Kind::CloseParen)?;
            return Ok(value);
        }
        if let Some(kept) = self.kept_generator()? {
            self.expect(Kind::CloseParen)?;
            return Ok(kept);
        }
        let start = self.mark();
        let value = self.spread_or(Kind::Star, true)?;
        if matches!(self.tok.kind, Kind::For | Kind::Async) {
            let value = self.comprehension(lo, start, value, Gives::Each(Way::Generator))?;
            self.expect(Kind::CloseParen)?;
            self.tree.expr_spans[value.index()].hi = self.last;
            return Ok(value);
        }
        let is_tuple = self.is(Kind::Comma);
        if let (Expr::Spread(_), false) = (self.tree[value], is_tuple) {
            return fail(ALONE, self.tree.span(value), "");
        }
        let value = if is_tuple { self.tuple(value, lo, true)? } else { value };
        self.expect(Kind::CloseParen)?;
        if is_tuple {
            self.tree.expr_spans[value.index()].hi = self.last;
        }
        Ok(value)
    }
}

/// The part of a value that one of several targets gets.
fn part_for(targets: &[(Target, Span)], index: usize, of: ExprId) -> Expr {
    let Some(rest) = targets.iter().position(|t| matches!(t.0, Target::Rest(_))) else {
        return Expr::Part { of, index: index as u16, count: targets.len() as u16 };
    };
    if index == rest {
        return Expr::OtherParts { of, before: rest as u16, after: (targets.len() - rest - 1) as u16 };
    }
    let index = if index < rest { index as i16 } else { index as i16 - targets.len() as i16 };
    Expr::PartOfMany { of, index, least: targets.len() as u16 - 1 }
}

fn only_one_rest(targets: &[(Target, Span)]) -> Result<()> {
    let mut all = targets.iter().filter(|t| matches!(t.0, Target::Rest(_)));
    if let (Some(first), Some(second)) = (all.next(), all.next()) {
        let problem = Diagnostic::new("E0102", "only one name can get the rest", second.1, "");
        return Err(Box::new(problem.also(first.1, "this one gets it")));
    }
    let inner = targets.iter().filter_map(|t| if let Target::Several(inner) = &t.0 { Some(inner) } else { None });
    { inner }.try_for_each(|inner| only_one_rest(inner))
}

/// The operator inside `+=` and its relatives.
#[inline]
fn updates(kind: Kind) -> Option<BinaryOp> {
    Some(match kind {
        Kind::PlusEq => BinaryOp::Add,
        Kind::MinusEq => BinaryOp::Sub,
        Kind::StarEq => BinaryOp::Mul,
        Kind::SlashEq => BinaryOp::Div,
        Kind::SlashSlashEq => BinaryOp::FloorDiv,
        Kind::PercentEq => BinaryOp::Mod,
        Kind::StarStarEq => BinaryOp::Pow,
        Kind::AmpEq => BinaryOp::And,
        Kind::BarEq => BinaryOp::Or,
        Kind::CaretEq => BinaryOp::Xor,
        Kind::LessLessEq => BinaryOp::Shl,
        Kind::GreaterGreaterEq => BinaryOp::Shr,
        Kind::AtEq => BinaryOp::MatMul,
        _ => return None,
    })
}

#[cold]
fn fail<T>(title: impl Into<String>, span: Span, label: &str) -> Result<T> {
    Err(Box::new(Diagnostic::new("E0102", title, span, label)))
}

#[cold]
fn unsupported<T>(what: &str, span: Span) -> Result<T> {
    Err(Box::new(Diagnostic::unsupported(what, span)))
}
