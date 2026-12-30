//! Classes with all that can stand above and inside of them.

use super::data::Options;
use super::enums::Checks;
use super::flags::Boundary;
use super::operators::{self, Operator};
use super::overloads::Overload;
use super::tuples::Way;
use super::waiting::Waiting;
use super::*;

/// What an imported name helps to say. The parser does all that has to be done for these.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Helper {
    /// `from __future__ import annotations`
    Annotations,
    DataClass,
    Field,
    /// `_: KW_ONLY`
    ByName,
    /// `replace`, which makes an object like another one.
    Replace {
        only_data: bool,
    },
    /// A base class that adds nothing.
    Base,
    /// `metaclass=ABCMeta` says the same.
    Meta,
    Abstract,
    Override,
    /// `functools.cached_property`
    Cached,
    /// `deprecated` from `warnings`
    Deprecated,
    /// `@final`
    Last,
    Overload,
    Optional,
    Union,
    /// `List` and the like, which are the built-in ones under another name.
    Container(Sym),
    ClassVar,
    /// `NoReturn` or `Never`
    Never,
    AssertNever,
    Cast,
    /// `assert_type`, which only says something to the checker.
    AssertType,
    /// `Annotated[T, ...]` is `T`.
    Annotated,
    /// `AnyStr`, which is a type variable for `str` and `bytes`.
    AnyStr,
    /// `@no_type_check` and the like, which change nothing while a program runs.
    Remark,
    Final,
    /// `Self`
    Own,
    /// `TYPE_CHECKING`
    TypeChecking,
    /// `Iterator`: something to go over once.
    Each,
    /// `Generator`, `Coroutine` and the like.
    Waits(Waiting),
    /// `Sequence` and the like: what it is as a type, which takes several kinds of values for a
    /// parameter, and the class of the library that it is as a base.
    View(Sym, &'static str),
    /// `TextIO` and `IO`, or `BinaryIO`: the class in the library that stands for all of them.
    File(&'static str),
    /// `NoneType`, the class of `None`
    Nothing,
    /// `TypeVar` itself, and what it made: a place in [`Tree::type_vars`].
    NewTypeVar,
    /// `ParamSpec`, which makes one too.
    NewParamSpec,
    /// `TypeVarTuple`, too.
    NewTypeVarTuple,
    TypeVar(u16),
    /// `Unpack[Ts]` is another way to write `*Ts`.
    Unpack,
    Generic,
    Protocol,
    /// `@runtime_checkable`
    Checkable,
    /// `TypeAlias`
    Alias,
    /// `NewType`
    NewType,
    /// `Enum`, `IntEnum` or `StrEnum`
    Enum(Like),
    /// `Flag` or `IntFlag`
    Flag(Like),
    /// `STRICT` and the like, and the class that has them.
    Boundary(Boundary),
    Boundaries,
    /// `EJECT`, which would make something else than a flag.
    Eject,
    NamedTuple,
    /// `namedtuple`, which makes such a class.
    NewNamedTuple,
    /// `make_dataclass`, which makes a data class.
    NewData,
    /// `fields` and `is_dataclass`, which ask one about its fields.
    Fields,
    IsData,
    /// `InitVar`
    InitVar,
    TypedDict,
    /// `Required[...]` or `NotRequired[...]`, or `ReadOnly[...]`, which says neither.
    Key(Option<bool>),
    /// `auto`, which makes the value of a member.
    Auto,
    /// `@unique`
    Unique,
    /// `@verify`
    Verify,
    /// `member(...)` or `nonmember(...)`, which say whether something in an enum is a member.
    Member(bool),
    /// `property` of `enum`, which is like the one that is built in.
    Property,
    /// `ReprEnum`: the members look like the number or the text that they are.
    ReprEnum,
    /// `@update_abstractmethods`, which has nothing to do here.
    Updated,
    /// `@abstractclassmethod` and the like, which are two decorators in one.
    AbstractKind(MethodKind),
    /// `@singledispatch` or `@singledispatchmethod`
    Dispatch {
        is_method: bool,
    },
    PartialMethod,
    /// `update_wrapper`
    Update,
    /// `@wraps`
    Wraps,
    /// `@total_ordering`
    Ordering,
    /// `ContextDecorator` and the one for `async with`, and the function of the library that is
    /// the `__call__` of a class with it.
    Decorates(&'static str),
    /// Something from `operator`
    Operator(Operator, &'static str),
    /// `@contextmanager`
    Manager,
    /// `@asynccontextmanager`
    AsyncManager,
    /// `suppress`, which is an `except` that does nothing.
    Suppress,
    /// Something that another module has: the module, or nothing if it needs no import, and
    /// its name there.
    Elsewhere(&'static str, &'static str),
}

impl Helper {
    /// What this is as the base of a class: the file of the library and the class there.
    fn class(self) -> Option<(&'static str, &'static str)> {
        match self {
            Helper::View(_, class) => Some(("builtins.abstract", class)),
            Helper::Each => Some(("builtins.abstract", "_Iterator")),
            _ => None,
        }
    }
}

pub(super) fn helper(module: &str, name: &str) -> Option<Helper> {
    Some(match (module, name) {
        ("__future__", "annotations") => Helper::Annotations,
        ("dataclasses", "dataclass") => Helper::DataClass,
        ("dataclasses", "field") => Helper::Field,
        ("dataclasses", "KW_ONLY") => Helper::ByName,
        ("dataclasses", "InitVar") => Helper::InitVar,
        ("dataclasses", "fields") => Helper::Fields,
        ("dataclasses", "is_dataclass") => Helper::IsData,
        ("dataclasses", "make_dataclass") => Helper::NewData,
        ("dataclasses", "replace") => Helper::Replace { only_data: true },
        ("copy", "replace") => Helper::Replace { only_data: false },
        ("abc", "ABC") => Helper::Base,
        ("abc", "ABCMeta") => Helper::Meta,
        ("abc", "abstractmethod") => Helper::Abstract,
        ("abc", "abstractclassmethod") => Helper::AbstractKind(MethodKind::Class),
        ("abc", "abstractstaticmethod") => Helper::AbstractKind(MethodKind::Static),
        ("abc", "abstractproperty") => Helper::AbstractKind(MethodKind::Property),
        ("abc", "get_cache_token") => Helper::Elsewhere("builtins.checks", "get_cache_token"),
        ("abc", "update_abstractmethods") => Helper::Updated,
        ("typing", "override") => Helper::Override,
        ("functools", "cached_property") => Helper::Cached,
        ("warnings", "deprecated") => Helper::Deprecated,
        ("typing", "final") => Helper::Last,
        ("typing", "overload") => Helper::Overload,
        ("typing", "Optional") => Helper::Optional,
        ("typing", "Union") => Helper::Union,
        ("typing", "List") => Helper::Container(Sym::of(Builtin::List)),
        ("typing", "Dict") => Helper::Container(Sym::of(Builtin::Dict)),
        ("typing", "Set") => Helper::Container(Sym::of(Builtin::Set)),
        ("typing", "Tuple") => Helper::Container(Sym::of(Builtin::Tuple)),
        ("typing", "Text") => Helper::Container(Sym::of(Builtin::Str)),
        ("typing", "FrozenSet") => Helper::Elsewhere("", "frozenset"),
        ("builtins", "_closers") => Helper::Elsewhere("", "_closers"),
        ("typing", "Deque") => Helper::Elsewhere("collections", "deque"),
        ("typing", "DefaultDict") => Helper::Elsewhere("collections", "defaultdict"),
        ("typing", "OrderedDict") => Helper::Elsewhere("collections", "OrderedDict"),
        ("typing", "Counter") => Helper::Elsewhere("collections", "Counter"),
        ("typing", "Pattern") => Helper::Elsewhere("re", "Pattern"),
        ("typing", "Match") => Helper::Elsewhere("re", "Match"),
        ("typing", "Any") => Helper::Container(Sym::ANY),
        ("typing", "Literal") => Helper::Container(Sym::LITERAL),
        ("typing", "LiteralString") => Helper::Container(Sym::of(Builtin::Str)),
        ("typing", "Concatenate") => Helper::Container(Sym::CONCATENATE),
        ("typing", "TypeGuard") => Helper::Container(Sym::TYPE_GUARD),
        ("typing", "TypeIs") => Helper::Container(Sym::TYPE_IS),
        ("typing", "Annotated") => Helper::Annotated,
        ("typing", "AnyStr") => Helper::AnyStr,
        ("typing", "assert_type") => Helper::AssertType,
        ("typing", "no_type_check" | "dataclass_transform" | "disjoint_base") => Helper::Remark,
        ("typing", name @ ("reveal_type" | "NoDefault" | "NoExtraItems")) => {
            let names = ["reveal_type", "NoDefault", "NoExtraItems"];
            Helper::Elsewhere("builtins.typing", names.into_iter().find(|&known| known == name)?)
        }
        ("typing", "ClassVar") => Helper::ClassVar,
        ("typing", "NoReturn" | "Never") => Helper::Never,
        // The library says so itself, and only means a text.
        ("typing", "StrPath") => Helper::Container(Sym::of(Builtin::Str)),
        ("typing", "assert_never") => Helper::AssertNever,
        ("typing", "cast") => Helper::Cast,
        ("typing", "Final") => Helper::Final,
        ("typing", "Self") => Helper::Own,
        ("typing", "Type") => Helper::Container(Sym::TYPE),
        ("types", "TracebackType") => Helper::Elsewhere("builtins", "_traceback"),
        ("types", "SimpleNamespace") => Helper::Elsewhere("types", "SimpleNamespace"),
        ("types", "MappingProxyType") => Helper::Elsewhere("types", "mappingproxy"),
        ("types", "GeneratorType") => Helper::Waits(Waiting::Generator),
        ("types", "CoroutineType") => Helper::Waits(Waiting::Coroutine),
        ("types", "AsyncGeneratorType") => Helper::Waits(Waiting::AsyncGenerator),
        ("types", "FrameType") => Helper::Elsewhere("builtins.system", "FrameType"),
        ("types", "NoneType") => Helper::Nothing,
        ("types", "EllipsisType") => Helper::Elsewhere("builtins.values", "_ellipsis"),
        ("typing" | "collections.abc", "Callable") => Helper::Container(Sym::CALLABLE),
        ("typing" | "collections.abc", "Iterator") => Helper::Each,
        ("typing" | "collections.abc", "Generator") => Helper::Waits(Waiting::Generator),
        ("typing" | "collections.abc", "Coroutine") => Helper::Waits(Waiting::Coroutine),
        ("typing" | "collections.abc", "Awaitable") => Helper::Waits(Waiting::Awaitable),
        ("typing", "_Wait") => Helper::Waits(Waiting::Wait),
        ("typing" | "collections.abc", "AsyncIterable") => Helper::Waits(Waiting::AsyncIterable),
        ("typing" | "collections.abc", "AsyncIterator") => Helper::Waits(Waiting::AsyncIterator),
        ("typing" | "collections.abc", "AsyncGenerator") => Helper::Waits(Waiting::AsyncGenerator),
        ("typing" | "collections.abc", "Iterable") => Helper::View(Sym::ITERABLE, "_Iterable"),
        // Whether something can be a key shows when it becomes one.
        ("typing" | "collections.abc", "Hashable") => Helper::View(Sym::OBJECT, "_Hashable"),
        ("collections.abc", "Buffer") => Helper::Elsewhere("builtins.protocols", "Buffer"),
        ("typing" | "collections.abc", "Sized") => Helper::Elsewhere("builtins.protocols", "Sized"),
        ("typing" | "collections.abc", "Container") => Helper::Elsewhere("builtins.protocols", "Container"),
        ("typing" | "collections.abc", "Reversible") => Helper::Elsewhere("builtins.protocols", "Reversible"),
        ("typing" | "collections.abc", "MappingView") => Helper::Elsewhere("builtins.protocols", "MappingView"),
        ("typing" | "collections.abc", "KeysView") => Helper::Elsewhere("builtins.protocols", "KeysView"),
        ("typing" | "collections.abc", "ItemsView") => Helper::Elsewhere("builtins.protocols", "ItemsView"),
        ("typing" | "collections.abc", "ValuesView") => Helper::Elsewhere("builtins.protocols", "ValuesView"),
        ("typing", "SupportsInt") => Helper::Elsewhere("builtins.protocols", "SupportsInt"),
        ("typing", "SupportsFloat") => Helper::Elsewhere("builtins.protocols", "SupportsFloat"),
        ("typing", "SupportsComplex") => Helper::Elsewhere("builtins.protocols", "SupportsComplex"),
        ("typing", "SupportsBytes") => Helper::Elsewhere("builtins.protocols", "SupportsBytes"),
        ("typing", "SupportsIndex") => Helper::Elsewhere("builtins.protocols", "SupportsIndex"),
        ("typing", "SupportsAbs") => Helper::Elsewhere("builtins.protocols", "SupportsAbs"),
        ("typing", "SupportsRound") => Helper::Elsewhere("builtins.protocols", "SupportsRound"),
        ("typing" | "collections.abc", "Collection") => Helper::View(Sym::COLLECTION, "_Collection"),
        ("typing" | "collections.abc", "Sequence") => Helper::View(Sym::SEQUENCE, "_Sequence"),
        ("typing" | "collections.abc", "Mapping") => Helper::View(Sym::MAPPING, "_Mapping"),
        ("typing" | "collections.abc", "MutableSequence") => Helper::View(Sym::MUTABLE_SEQUENCE, "_MutableSequence"),
        ("typing" | "collections.abc", "MutableMapping") => Helper::View(Sym::MUTABLE_MAPPING, "_MutableMapping"),
        ("typing" | "collections.abc", "MutableSet") => Helper::View(Sym::MUTABLE_SET, "_MutableSet"),
        ("typing", "AbstractSet") | ("collections.abc", "Set") => Helper::View(Sym::ABSTRACT_SET, "_Set"),
        ("typing", "TextIO" | "IO") => Helper::File("TextIOBase"),
        ("typing", "BinaryIO") => Helper::File("BufferedIOBase"),
        ("typing", "TypeVar") => Helper::NewTypeVar,
        ("typing", "ParamSpec") => Helper::NewParamSpec,
        ("typing", "TypeVarTuple") => Helper::NewTypeVarTuple,
        ("typing", "Unpack") => Helper::Unpack,
        ("typing", "Generic") => Helper::Generic,
        ("typing", "Protocol") => Helper::Protocol,
        ("typing", "runtime_checkable") => Helper::Checkable,
        ("typing", "TypeAlias") => Helper::Alias,
        ("typing", "NewType") => Helper::NewType,
        ("typing", "NamedTuple") => Helper::NamedTuple,
        ("collections", "namedtuple") => Helper::NewNamedTuple,
        ("typing", "TypedDict") => Helper::TypedDict,
        ("typing", "Required") => Helper::Key(Some(true)),
        ("typing", "NotRequired") => Helper::Key(Some(false)),
        ("typing", "ReadOnly") => Helper::Key(None),
        ("enum", "Enum") => Helper::Enum(Like::Nothing),
        ("enum", "IntEnum") => Helper::Enum(Like::Int { is_plain: true }),
        ("enum", "StrEnum") => Helper::Enum(Like::Text { is_plain: true }),
        ("enum", "Flag") => Helper::Flag(Like::Nothing),
        ("enum", "IntFlag") => Helper::Flag(Like::Int { is_plain: true }),
        ("enum", "FlagBoundary") => Helper::Boundaries,
        ("enum", "STRICT") => Helper::Boundary(Boundary::Strict),
        ("enum", "CONFORM") => Helper::Boundary(Boundary::Conform),
        ("enum", "KEEP") => Helper::Boundary(Boundary::Keep),
        ("enum", "auto") => Helper::Auto,
        ("enum", "EJECT") => Helper::Eject,
        ("enum", "ReprEnum") => Helper::ReprEnum,
        ("enum", "unique") => Helper::Unique,
        ("enum", "verify") => Helper::Verify,
        ("enum", "member") => Helper::Member(true),
        ("enum", "nonmember") => Helper::Member(false),
        ("enum", "property") => Helper::Property,
        ("enum", "EnumCheck") => Helper::Elsewhere("builtins.checks", "EnumCheck"),
        ("enum", "UNIQUE") => Helper::Elsewhere("builtins.checks", "UNIQUE"),
        ("enum", "CONTINUOUS") => Helper::Elsewhere("builtins.checks", "CONTINUOUS"),
        ("enum", "NAMED_FLAGS") => Helper::Elsewhere("builtins.checks", "NAMED_FLAGS"),
        ("enum", "bin") => Helper::Elsewhere("builtins.checks", "bin"),
        ("enum", "show_flag_values") => Helper::Elsewhere("builtins.checks", "show_flag_values"),
        ("functools", "singledispatch") => Helper::Dispatch { is_method: false },
        ("functools", "singledispatchmethod") => Helper::Dispatch { is_method: true },
        ("functools", "partialmethod") => Helper::PartialMethod,
        ("functools", "update_wrapper") => Helper::Update,
        ("functools", "wraps") => Helper::Wraps,
        ("functools", "total_ordering") => Helper::Ordering,
        ("contextlib", "contextmanager") => Helper::Manager,
        ("contextlib", "asynccontextmanager") => Helper::AsyncManager,
        ("contextlib", "AbstractAsyncContextManager") => Helper::Waits(Waiting::AsyncManager),
        ("typing", "AsyncContextManager") => Helper::Waits(Waiting::AsyncManager),
        ("contextlib", "suppress") => Helper::Suppress,
        ("contextlib", "ContextDecorator") => Helper::Decorates("_decorate"),
        ("contextlib", "AsyncContextDecorator") => Helper::Decorates("_decorate_later"),
        ("typing", "TYPE_CHECKING") => Helper::TypeChecking,
        ("operator", "countOf") => Helper::Elsewhere("", "_count_of"),
        ("operator", "indexOf") => Helper::Elsewhere("", "_index_of"),
        ("operator", name) => return operators::with_name(name),
        _ => return None,
    })
}

/// What stands above a class or a method.
#[derive(Clone, Default)]
pub(super) struct Above<'a> {
    data: Option<Data>,
    /// How a call gives the attributes of a data class.
    given: Given,
    pub kind: MethodKind,
    pub remarks: Remarks,
    /// What takes the function and gives something else in its place, from top to bottom.
    pub wrappers: Vec<Span>,
    /// `@wraps(other)`, and the variable with the name of the other function.
    pub renamed: [Option<Name>; 4],
    /// The property that a method sets.
    pub sets: Option<Sym>,
    /// The property that a method deletes.
    pub deletes: Option<Sym>,
    /// `@cached_property`
    pub is_cached: bool,
    /// `@singledispatch`, and the name for one of the versions of such a function.
    pub is_dispatched: bool,
    is_version: bool,
    pub version: Option<Sym>,
    /// `@deprecated(...)`, without the `@`.
    pub deprecated: Option<Span>,
    /// `@unique` and `@verify(...)`
    checks: Checks,
    /// `@total_ordering`
    is_ordered: bool,
    /// The function has this name, whatever is written there.
    pub name: Option<Sym>,
    /// `@overload`, and for the function itself, the one that it is read for.
    pub is_overload: bool,
    pub overload: Option<Overload<'a>>,
    is_checkable: bool,
}

/// What stands in the parentheses after the name of a class.
#[derive(Default)]
struct Bases {
    first: Option<Name>,
    /// The types in the brackets after it.
    types: Option<ExprId>,
    /// It is an enum.
    like: Option<Like>,
    /// It has the base `ReprEnum`.
    counts: bool,
    /// It is a `Flag` or an `IntFlag`.
    boundary: Option<Boundary>,
    /// The type of all values, if a base says it.
    value_type: Option<ExprId>,
    /// It is a `NamedTuple`.
    is_tuple: bool,
    /// The call of `namedtuple` that says so.
    call: Option<tuples::Call>,
    /// It is a `TypedDict`, and whether its keys have to be there.
    total: Option<bool>,
    is_protocol: bool,
    /// The function of the library that makes a decorator of its objects.
    decorates: Option<&'static str>,
    /// What the bases want to know about it.
    options: Vec<subclassed::Given>,
}

impl<'a> Parser<'a> {
    pub(super) fn helper(&self, name: Sym) -> Option<Helper> {
        self.helper_in(self.file, name)
    }

    /// The same for a name in another file.
    pub(super) fn helper_in(&self, file: usize, name: Sym) -> Option<Helper> {
        self.files[file].helpers.iter().find(|h| h.0 == name).map(|h| h.1)
    }

    pub(super) fn makes_type_var(&self, name: Sym) -> bool {
        matches!(self.helper(name), Some(Helper::NewTypeVar | Helper::NewParamSpec | Helper::NewTypeVarTuple))
    }

    /// Whether this is a `replace`, and then if it only takes objects of data classes.
    pub(super) fn replaces(&self, name: Sym) -> Option<bool> {
        match self.helper(name)? {
            Helper::Replace { only_data } => Some(only_data),
            _ => None,
        }
    }

    pub(super) fn is_suppress(&self, name: Sym) -> bool {
        self.helper(name) == Some(Helper::Suppress)
    }

    pub(super) fn is_auto(&self, name: Sym) -> bool {
        self.helper(name) == Some(Helper::Auto)
    }

    pub(super) fn makes_new_type(&self, name: Sym) -> bool {
        self.helper(name) == Some(Helper::NewType)
    }

    /// Reports `Movie = TypedDict("Movie", {"name": str})` and the like, which start here.
    pub(super) fn needs_class(&self, name: Sym) -> Result<()> {
        let base = match self.helper(name) {
            Some(Helper::TypedDict) => "TypedDict",
            Some(Helper::NamedTuple) => "NamedTuple",
            _ => return Ok(()),
        };
        let at = Span::new(self.ahead.lo, self.ahead.hi);
        let problem = Diagnostic::unsupported(&format!("calling `{base}` to make a class is"), at);
        Err(Box::new(problem.help(format!("write `class Name({base}):`, and a line like `name: str` for each part"))))
    }

    pub(super) fn names_type(&self, name: Sym) -> bool {
        self.helper(name) == Some(Helper::Alias)
    }

    /// Whether a name only means something in types.
    pub(super) fn is_type_helper(&self, name: Sym) -> bool {
        use Helper::*;
        let helper = self.helper(name);
        matches!(helper, Some(Optional | Union | Annotated | Container(_) | Each | Waits(_) | View(..) | File(_)))
    }

    /// Whether a name is `Any` or `Hashable`, which are whole types without brackets.
    pub(super) fn is_anything(&self, name: Sym) -> bool {
        matches!(self.helper(name), Some(Helper::Container(Sym::ANY) | Helper::View(Sym::OBJECT, _)))
    }

    pub(super) fn checks_types(&self, name: Sym) -> bool {
        self.helper(name) == Some(Helper::TypeChecking)
    }

    /// The classes that `isinstance` asks for. `Mapping` and the like are others there than as
    /// types. Returns whether `None` is one of them too.
    pub(super) fn name_tested(&mut self, classes: ExprId) -> Result<bool> {
        let name = match self.tree[classes] {
            Expr::Tuple(all) => {
                let mut has_none = false;
                for at in all.range() {
                    has_none |= self.name_tested(self.tree.items[at])?;
                }
                return Ok(has_none);
            }
            Expr::Binary(BinaryOp::Or, left, right) => {
                let has_none = self.name_tested(left)?;
                return Ok(self.name_tested(right)? || has_none);
            }
            Expr::Name(name) => name,
            _ => return Ok(false),
        };
        let has_none = matches!(self.helper(name), Some(Helper::View(Sym::OBJECT, _)));
        let class = match self.helper(name) {
            Some(Helper::View(_, class)) => self.library_class(("builtins.protocols", class))?,
            Some(Helper::Each) => self.library_class(("builtins.protocols", "_Iterator"))?,
            Some(Helper::Container(Sym::CALLABLE)) => Sym::of(Builtin::Callable),
            Some(Helper::Container(known)) if known.is_type() && known != Sym::OBJECT => known,
            _ if let Some(class) = self.without_types(name) => self.library_class(("builtins.protocols", class))?,
            _ => return Ok(false),
        };
        self.tree.exprs[classes.index()] = Expr::Name(class);
        Ok(has_none)
    }

    /// What `isinstance` asks for with `Reversible` and the like, which only take types elsewhere.
    fn without_types(&self, name: Sym) -> Option<&'static str> {
        const ALL: [&str; 7] =
            ["_Container", "_Reversible", "_KeysView", "_ItemsView", "_ValuesView", "_SupportsAbs", "_SupportsRound"];
        let class = self.tree.classes.iter().find(|class| class.name.sym == name && class.generic.is_some())?;
        let file = self.source.file_of(class.name.at);
        let is_it = |own: &&&str| own[1..] == *self.tree.name(class.name);
        ALL.iter().find(is_it).copied().filter(|_| self.source.module("builtins.protocols") == Some(file))
    }

    /// An expression that says what type something has.
    pub(super) fn annotation(&mut self) -> Result<ExprId> {
        let outer = std::mem::replace(&mut self.in_type, true);
        let ty = self.expression();
        self.in_type = outer;
        ty
    }

    /// With `-> Iterator[int]`, an `__iter__` that returns its own object gives one of this class.
    pub(super) fn end_own_iterator(&mut self, body: StmtId, params: &[Param], returns: Option<ExprId>) {
        let (Some(ty), Some(class), Some(object)) = (returns, self.class_name, params.first()) else { return };
        let is_iterator = matches!(self.tree[ty], Expr::Item { object, .. }
            if matches!(self.tree[object], Expr::Name(Sym::ITER)));
        let mut returned = self.tree.stmts[body.0 as usize..].iter().filter_map(|stmt| match stmt.kind {
            StmtKind::Return(value) => Some(value),
            _ => None,
        });
        let is_object = |value: Option<ExprId>| {
            value.is_some_and(|value| matches!(self.tree[value], Expr::Name(name) if name == object.name.sym))
        };
        if is_iterator && !self.yields && returned.next().is_some_and(is_object) && returned.all(is_object) {
            let at = self.tree.span(ty).lo;
            self.tree.exprs[ty.index()] = Expr::Name(class);
            self.tree.note_own(at);
        }
    }

    /// A name in a type. Some only have a meaning there.
    pub(super) fn name_in_type(&mut self, name: Sym) -> Sym {
        if self.renamed.iter().any(|renamed| renamed.0 == name) {
            return self.meaning(name);
        }
        match self.helper(name) {
            Some(Helper::Container(known) | Helper::View(known, _)) => {
                self.has_any |= known == Sym::ANY;
                known
            }
            Some(Helper::Own) => {
                // The name that was just read.
                let at = self.last - self.tree.symbols.name(name).len() as u32;
                self.tree.note_own(at);
                self.class_name.unwrap_or(name)
            }
            Some(Helper::Each) if !self.is(Kind::OpenBracket) => Sym::ITER,
            Some(Helper::Waits(kind)) if !self.is(Kind::OpenBracket) => self.waiting_class(kind),
            Some(Helper::File(class)) => self.any_file(class),
            Some(Helper::TypeVar(number)) => self.type_var(number),
            Some(Helper::AnyStr) => self.text_or_bytes(),
            Some(_) => name,
            None => {
                let name = self.meaning(name);
                self.sentinel_type(name)
            }
        }
    }

    /// `Annotated[int, "in metres"]` from the bracket on, if this is its name. Everything after the
    /// type is for others, and nobody computes it.
    pub(super) fn annotated(&mut self, name: ExprId) -> Result<Option<ExprId>> {
        let is_it = matches!(self.tree[name], Expr::Name(name) if self.helper(name) == Some(Helper::Annotated));
        if !is_it {
            return Ok(None);
        }
        self.advance();
        let ty = self.annotation()?;
        if !self.is(Kind::Comma) {
            let help = "for example, `Annotated[int, \"in metres\"]`";
            return fail("`Annotated` needs something after the type", self.tree.span(name), help);
        }
        let mut depth = 1;
        while depth > 0 {
            match self.advance().kind {
                Kind::OpenBracket | Kind::OpenParen | Kind::OpenBrace => depth += 1,
                Kind::CloseBracket | Kind::CloseParen | Kind::CloseBrace => depth -= 1,
                Kind::End => return self.unexpected("a `]`"),
                _ => {}
            }
        }
        Ok(Some(ty))
    }

    /// `Optional[int]` and `Union[int, None]` are other words for `int | None`.
    pub(super) fn item_in_type(&mut self, object: ExprId, index: ExprId, lo: u32) -> ExprId {
        let helper = if let Expr::Name(name) = self.tree[object] { self.helper(name) } else { None };
        match (helper, self.tree[index]) {
            // `IO[str]` and `IO[bytes]`
            (_, kind) if matches!(self.tree[object], Expr::Name(name) if self.tree.symbols.name(name) == "TextIOBase") =>
            {
                if matches!(kind, Expr::Name(name) if name == Sym::of(Builtin::Bytes)) {
                    let class = self.any_file("BufferedIOBase");
                    self.tree.exprs[object.index()] = Expr::Name(class);
                }
                object
            }
            (Some(Helper::Optional), _) => {
                let none = self.add(Expr::NoneValue, lo);
                self.add(Expr::Binary(BinaryOp::Or, index, none), lo)
            }
            (Some(Helper::Union), Expr::Tuple(items)) => {
                let either = |this: &mut Self, all, item| this.add(Expr::Binary(BinaryOp::Or, all, item), lo);
                let first = self.tree.items[items.start as usize];
                items.range().skip(1).fold(first, |all, i| either(self, all, self.tree.items[i]))
            }
            (Some(Helper::Union | Helper::Final | Helper::ClassVar), _) => index,
            (Some(Helper::Unpack), _) => self.add(Expr::Spread(index), lo),
            (Some(Helper::Each), _) => {
                self.tree.exprs[object.index()] = Expr::Name(Sym::ITER);
                self.add(Expr::Item { object, index }, lo)
            }
            (Some(Helper::Waits(kind)), _) => self.waiting_type(kind, object, index, lo),
            _ => self.add(Expr::Item { object, index }, lo),
        }
    }

    /// Whether this is the name in `Literal["r", "w"]`.
    pub(super) fn is_literal(&self, object: ExprId) -> bool {
        matches!(self.tree[object], Expr::Name(Sym::LITERAL))
    }

    /// `Literal["r", "w"]`. A `None` in it goes next to it, as in `Literal["r"] | None`. In the
    /// library, this only chooses between the versions of a function, also `Literal[None]`.
    pub(super) fn literal_type(&mut self, object: ExprId, index: ExprId, lo: u32) -> ExprId {
        if Source::is_library(self.file) {
            return self.add(Expr::Item { object, index }, lo);
        }
        (self.tree.has_literals, self.tree.has_kinds) = (true, true);
        let is_none = |this: &Self, item| matches!(this.tree[item], Expr::NoneValue);
        if is_none(self, index) {
            return index;
        }
        let Expr::Tuple(items) = self.tree[index] else { return self.add(Expr::Item { object, index }, lo) };
        let mut values = self.tree.items[items.range()].to_vec();
        values.retain(|&item| !is_none(self, item));
        if values.len() == items.len as usize {
            return self.add(Expr::Item { object, index }, lo);
        }
        let index = match values[..] {
            [] => return self.tree.items[items.start as usize],
            [only] => only,
            _ => {
                let start = self.tree.items.len() as u32;
                self.tree.items.extend(&values);
                self.add(Expr::Tuple(List { start, len: values.len() as u32 }), lo)
            }
        };
        let some = self.add(Expr::Item { object, index }, lo);
        let none = self.add(Expr::NoneValue, lo);
        self.add(Expr::Binary(BinaryOp::Or, some, none), lo)
    }

    /// `"Node"` stands for the type that is written inside of the quotes.
    pub(super) fn quoted_type(&mut self) -> Result<ExprId> {
        let whole = self.tok;
        let text = self.lexer.text(whole);
        let is_plain = matches!(text.as_bytes(), [first, second, .., last] if first == last && first != second);
        if !is_plain || text.contains('\\') {
            return unsupported("this way to write a type is", self.span());
        }
        let after = (self.tok, self.ahead);
        let place = self.lexer.enter(whole.lo + 1, whole.hi - 1);
        self.refill();
        let ty = self.expression()?;
        if !self.is(Kind::End) {
            return self.unexpected("the end of the type");
        }
        self.lexer.leave(place);
        (self.tok, self.ahead) = after;
        self.advance();
        Ok(ty)
    }

    /// `@name`, once or more, and the class or method below.
    pub(super) fn decorated(&mut self) -> Result<()> {
        let above = self.above()?;
        match self.tok.kind {
            Kind::Class if !above.wrappers.is_empty() => unsupported("this decorator of a class is", above.wrappers[0]),
            Kind::Class if let Some(span) = above.deprecated => {
                let problem = Diagnostic::unsupported("`@deprecated` for a class is", span);
                Err(Box::new(problem.help("write it above the `__init__` of the class")))
            }
            Kind::Class if self.class.is_none() && !above.is_overload => self.class(above),
            Kind::Def if above.is_overload => self.overloads(above),
            Kind::Async if above.is_overload && self.ahead.kind == Kind::Def => self.overloads(above),
            Kind::Def if above.data.is_none() => self.function(above),
            Kind::Async if above.data.is_none() => self.async_statement(above),
            _ if above.data.is_some() => self.unexpected("a class after `@dataclass`"),
            _ => self.unexpected("a function after the decorator"),
        }
    }

    /// All decorators of what comes next.
    pub(super) fn above(&mut self) -> Result<Above<'a>> {
        let mut above = Above::default();
        while self.is(Kind::At) {
            let at = self.advance();
            if self.class.is_some() && self.is_cached() {
                self.skip_cached();
                above.is_cached = true;
                self.expect(Kind::Newline)?;
                continue;
            }
            if self.is_deprecated() {
                above.deprecated = Some(self.rest_of_line());
                self.expect(Kind::Newline)?;
                continue;
            }
            let is_known = self.is(Kind::Name) && self.ahead.kind != Kind::Dot && self.is_known_above(self.tok.sym);
            let is_setter = self.is_property(self.tok.sym) && self.ahead.kind == Kind::Dot;
            if self.ahead.kind == Kind::Dot && self.is_dispatched(self.tok.sym) {
                if std::mem::replace(&mut above.is_version, true) {
                    return unsupported("a version for classes in several decorators is", self.span());
                }
                above.version = self.version_here(at.lo)?;
                self.expect(Kind::Newline)?;
                continue;
            }
            if !is_known && !is_setter {
                let wrapper = self.rest_of_line();
                above.wrappers.push(wrapper);
                self.expect(Kind::Newline)?;
                continue;
            }
            let name = self.name("a decorator")?;
            let span = Span::new(at.lo, self.last);
            let (helper, in_class) = (self.helper(name.sym), self.class.is_some() && !self.in_function);
            if is_setter {
                match self.changes_property()? {
                    "setter" => above.sets = Some(name.sym),
                    "deleter" => above.deletes = Some(name.sym),
                    _ => return unsupported("this decorator is", Span::new(self.tree.name_span(name).lo, self.last)),
                }
                self.expect(Kind::Newline)?;
                continue;
            }
            match (helper, self.tree.name(name)) {
                (Some(Helper::DataClass), _) if !in_class => (above.data, above.given) = self.data_options()?,
                (Some(Helper::Abstract), _) if in_class => above.remarks.is_abstract = true,
                (Some(Helper::Override), _) if in_class => above.remarks.is_override = true,
                (Some(Helper::Last), _) => above.remarks.is_final = true,
                (Some(Helper::Overload), _) => above.is_overload = true,
                (Some(Helper::Manager), _) => above.remarks.is_manager = true,
                (Some(Helper::AsyncManager), _) => above.remarks.is_async_manager = true,
                (Some(Helper::Unique), _) if !in_class => above.checks.is_unique = true,
                (Some(Helper::Verify), _) if !in_class => self.verified(&mut above.checks)?,
                (Some(Helper::Updated), _) if self.is(Kind::Newline) => {}
                (Some(Helper::AbstractKind(kind)), _) if in_class => {
                    above.remarks.is_abstract = true;
                    above.kind = kind;
                }
                (Some(Helper::Property), _) if in_class => above.kind = MethodKind::Property,
                (Some(Helper::Member(false)), _) if in_class => {}
                (Some(Helper::Ordering), _) if !in_class => above.is_ordered = true,
                (Some(Helper::Wraps), _) if !in_class => {
                    self.expect(Kind::OpenParen)?;
                    let (lo, id) = (self.tok.lo, self.open());
                    let object = self.expression()?;
                    above.renamed = self.names_of_wrapped(id, object, lo)?;
                    if self.is(Kind::Comma) {
                        return unsupported("this argument of `wraps` is", self.span());
                    }
                    self.expect(Kind::CloseParen)?;
                }
                (Some(Helper::Dispatch { is_method }), _) if in_class == is_method => above.is_dispatched = true,
                (Some(Helper::Checkable), _) if !in_class => above.is_checkable = true,
                (Some(Helper::Remark), _) => _ = self.rest_of_line(),
                (None, "staticmethod") if in_class => above.kind = MethodKind::Static,
                (None, "classmethod") if in_class => above.kind = MethodKind::Class,
                (None, "property") if in_class => above.kind = MethodKind::Property,
                (None, text @ ("dataclass" | "abstractmethod" | "override" | "final")) => {
                    let module = match text {
                        "dataclass" => "dataclasses",
                        "abstractmethod" => "abc",
                        _ => "typing",
                    };
                    let problem =
                        Diagnostic::new("E0303", format!("`{text}` isn't defined"), self.tree.name_span(name), "");
                    return Err(Box::new(problem.help(format!("import it first: `from {module} import {text}`"))));
                }
                _ => return unsupported("this decorator is", span),
            }
            self.expect(Kind::Newline)?;
        }
        Ok(above)
    }

    /// Goes to the end of the line, which gets a look later.
    fn rest_of_line(&mut self) -> Span {
        let start = self.tok.lo;
        while !matches!(self.tok.kind, Kind::Newline | Kind::End) {
            self.advance();
        }
        Span::new(start, self.last)
    }

    /// `@total_ordering`: the comparisons that a class doesn't have, made of one that it has. The
    /// library has each of them as a function, such as `_gt_from_lt`.
    fn rest_of_order(&mut self, class: Name, base: Option<Name>, first: u32) -> Result<()> {
        const ALL: [(Sym, &str); 4] = [(Sym::LT, "lt"), (Sym::LE, "le"), (Sym::GT, "gt"), (Sym::GE, "ge")];
        let span = self.tree.name_span(class);
        if base.is_some() {
            return unsupported("`@total_ordering` for a class with a base is", span);
        }
        let own: Vec<Sym> = self.tree.functions[first as usize..]
            .iter()
            .filter(|function| function.class == self.class && function.inner.is_none())
            .map(|function| function.name.sym)
            .collect();
        let Some((_, from)) = ALL.iter().find(|one| own.contains(&one.0)) else {
            return fail("`@total_ordering` needs `__lt__` or another comparison that it can use", span, "");
        };
        for (name, text) in ALL.iter().filter(|one| !own.contains(&one.0)) {
            self.method_of_library("functools", &format!("_{text}_from_{from}"), *name)?;
        }
        Ok(())
    }

    /// Gives this class all versions of a function of the library as its method `name`.
    fn method_of_library(&mut self, module: &str, function: &str, name: Sym) -> Result<()> {
        let file = self.source.module(module).expect("the library has it");
        let own_type = self.tree.symbols.known("Self");
        let (text, start) = (self.source.text_of(file), self.source.range(file).start);
        let is_it = |at: usize, header: &str| {
            text[at + header.len()..].starts_with(['(', '[']) && (at == 0 || text.as_bytes()[at - 1] == b'\n')
        };
        let header = format!("def {function}");
        let all = text.match_indices(&header).map(|found| found.0).filter(|&at| is_it(at, &header));
        self.last_defined = None;
        for at in all {
            let line = (start + at) as u32;
            let lexer = std::mem::replace(&mut self.lexer, Lexer::starting_at(self.source, file, line, vec![]));
            let here = (self.tok, self.ahead, self.last, std::mem::replace(&mut self.file, file));
            let in_library = std::mem::replace(&mut self.in_library, true);
            self.tok = self.lexer.next(&mut self.tree.symbols);
            self.ahead = self.lexer.next(&mut self.tree.symbols);
            self.here().helpers.push((own_type, Helper::Own));
            let result = self.function(Above { name: Some(name), ..Above::default() });
            self.here().helpers.pop();
            (self.tok, self.ahead, self.last, self.file) = here;
            (self.lexer, self.in_library) = (lexer, in_library);
            result?;
        }
        Ok(())
    }

    /// Whether the class so far has a property with this name.
    fn is_property(&self, name: Sym) -> bool {
        let is_it = |f: &Function| {
            f.name.sym == name && f.kind == MethodKind::Property && f.class == self.class && !f.remarks.is_hidden
        };
        self.class.is_some() && self.tree.functions.iter().rev().any(is_it)
    }

    /// Whether a decorator means something to the compiler.
    fn is_known_above(&self, name: Sym) -> bool {
        const KNOWN: [&str; 7] =
            ["dataclass", "abstractmethod", "override", "final", "staticmethod", "classmethod", "property"];
        self.helper(name).is_some() || KNOWN.contains(&self.tree.symbols.name(name))
    }

    /// `f = above(f)` after `@above` and the function `f`. Of several, the lowest comes first.
    pub(super) fn wrapped(&mut self, target: Name, function: Name, wrappers: &[Span]) -> Result<ExprId> {
        let id = self.open();
        let mut above = vec![];
        for &span in wrappers {
            let after = (self.tok, self.ahead, self.last);
            let place = self.lexer.enter(span.lo, span.hi);
            self.refill();
            above.push(self.expression()?);
            if !self.is(Kind::End) {
                return self.unexpected("the end of the decorator");
            }
            self.lexer.leave(place);
            (self.tok, self.ahead, self.last) = after;
        }
        let mut value = self.add(Expr::Name(function.sym), function.at);
        for (&callee, &span) in above.iter().zip(wrappers).rev() {
            let start = self.tree.args.len() as u32;
            self.tree.args.extend([callee, value].map(|value| Arg { name: None, value }));
            let above = self.tree[callee];
            value = match above {
                // `lru_cache(maxsize=9)(f)` is `lru_cache(f, maxsize=9)` in the library.
                Expr::Call { callee: name, args } if self.is_from(name, "functools", "lru_cache") => {
                    self.tree.args.extend_from_within(args.range());
                    self.tree.exprs[callee.index()] = Expr::NoneValue;
                    self.add(Expr::Call { callee: name, args: List { start: start + 1, len: args.len + 1 } }, span.lo)
                }
                Expr::Attribute { object, name } => {
                    self.tree.args[start as usize].value = object;
                    self.tree.exprs[callee.index()] = Expr::NoneValue;
                    self.add(Expr::Method { name, args: List { start, len: 2 } }, span.lo)
                }
                _ => self.add(Expr::Apply(List { start, len: 2 }), span.lo),
            };
            self.tree.expr_spans[value.index()] = span;
        }
        self.close(id, StmtKind::Assign { target, value });
        self.tree.stmt_spans[id.0 as usize] = self.tree.name_span(target);
        Ok(value)
    }

    /// The options in `@dataclass(frozen=True)`.
    fn data_options(&mut self) -> Result<(Option<Data>, Given)> {
        let (mut data, mut given) = (Data::default(), Given::default());
        if !self.eat(Kind::OpenParen) {
            return Ok((Some(data), given));
        }
        while !self.is(Kind::CloseParen) {
            let name = self.name("an option")?;
            self.expect(Kind::Assign)?;
            self.data_option(name, "@dataclass", &mut data, &mut given)?;
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseParen)?;
        Ok((Some(data), given))
    }

    /// The value of one of them, for the decorator or the function `of`.
    pub(super) fn data_option(&mut self, name: Name, of: &str, data: &mut Data, given: &mut Given) -> Result<()> {
        const ALL: [&str; 10] =
            ["frozen", "order", "eq", "slots", "init", "repr", "kw_only", "unsafe_hash", "weakref_slot", "match_args"];
        let is_on = match self.tok.kind {
            Kind::True => true,
            Kind::False => false,
            _ if ALL.contains(&self.tree.name(name)) => return self.unexpected("`True` or `False`"),
            _ => false,
        };
        self.advance();
        match (self.tree.name(name), is_on) {
            ("frozen", on) => data.frozen = on,
            ("order", on) => data.order = on,
            ("eq", on) => data.eq = on,
            // Objects never have more attributes than their class says.
            ("slots", on) => data.slots = on,
            ("init" | "repr" | "match_args", true) | ("kw_only" | "unsafe_hash" | "weakref_slot", false) => {}
            ("kw_only", true) => *given = Given::ByName,
            (text, _) => {
                return unsupported(&format!("the option `{text}` of `{of}` is"), self.tree.name_span(name));
            }
        }
        Ok(())
    }

    pub(super) fn class(&mut self, above: Above<'a>) -> Result<()> {
        if self.in_function || self.in_loop || self.depth > 0 {
            return unsupported("a class inside other code is", self.span());
        }
        let own = match self.inside.take() {
            Some(own) => own,
            None => self.meaning(self.ahead.sym),
        };
        self.read_nested(own)?;
        let mut id = self.open();
        let at = self.advance().lo;
        let mut name = self.name("a class name")?;
        match self.tree.nested.iter().any(|nested| nested.class.sym == own) {
            true => name.sym = own,
            false => name = self.define(name)?,
        }
        let generic = self.start_generic();
        self.in_header = true;
        self.type_parameters()?;
        let bases = self.base_class(&generic)?;
        let Bases { first: base, types: base_types, like, boundary, value_type, .. } = bases;
        let Bases { is_tuple, call, total, is_protocol, decorates, mut options, counts, .. } = bases;
        if total.is_some() && (like.is_some() || is_tuple || is_protocol || above.data.is_some()) {
            return unsupported("a `TypedDict` that is something else too is", self.tree.name_span(name));
        }
        if is_tuple && (base.is_some() || like.is_some() || is_protocol || above.data.is_some()) {
            return unsupported("a `NamedTuple` that is something else too is", self.tree.name_span(name));
        }
        let mut given = (above.data.is_some() || is_tuple && call.is_none()).then_some(above.given);
        if above.is_checkable && !is_protocol {
            return fail("`@runtime_checkable` is only for a protocol", self.tree.name_span(name), "");
        }
        if above.checks != Checks::default() && like.is_none() {
            return fail("`@unique` and `@verify` are only for an enum", self.tree.name_span(name), "");
        }
        self.members = like.map(|like| Members::new(like, value_type, boundary, above.checks));
        if let Some(members) = &mut self.members {
            members.counts = counts;
        }
        self.base = base;
        let is_test = !self.in_library && self.is_for_tests(base)?;
        self.in_tests = is_test || self.set_up.contains(&name.at);
        if is_test {
            self.tests.push(self.tree.classes.len() as u32);
        }
        (self.in_protocol, self.total) = (is_protocol, total);
        self.in_header = false;
        self.in_tuple = is_tuple && call.is_some() || base.is_some_and(|base| self.is_tuple_class(base));
        (self.init, self.unhashed) = (None, false);
        if like.is_some() && boundary.is_none() {
            id = self.read_init(name, id)?;
        }
        (self.class, self.class_name) = (Some(self.tree.classes.len() as u32), Some(name.sym));
        self.last_defined = None;
        let first = self.tree.functions.len() as u32;
        self.first_shared = self.tree.shared.len();
        self.keep_options(&mut options)?;
        let mut fields = call.as_ref().map_or(vec![], |call| call.fields.clone());
        let sees = self.enter_scope(name.sym);
        self.expect(Kind::Colon)?;
        let (code, from) = (like.is_some().then(|| self.again()), self.tok.lo);
        let (mut body, mut above_it) = (Body::default(), vec![]);
        if self.eat(Kind::Newline) {
            // A program might need nothing of a class of the library but its name.
            let is_empty = self.in_library && !self.is(Kind::Indent);
            if !is_empty && !self.eat(Kind::Indent) {
                return self.unexpected("an indented block after `class`");
            }
            self.depth += 1;
            let around = self.around();
            let start = self.next_stmt();
            while !is_empty && !matches!(self.tok.kind, Kind::Dedent | Kind::End) {
                let from = self.tok.lo;
                if let Err(problem) = self.members_on_line(&mut body, &mut fields, &mut given) {
                    self.recover(problem, from, &around)?;
                }
            }
            self.note_doc(name, start);
            if like.is_some() {
                above_it = self.methods_above(first, from)?;
            }
            self.depth -= 1;
            if !is_empty {
                let last = self.last;
                self.eat(Kind::Dedent);
                self.last = last;
            }
        } else {
            let start = self.next_stmt();
            self.members_on_line(&mut body, &mut fields, &mut given)?;
            self.note_doc(name, start);
            if like.is_some() {
                self.depth += 1;
                above_it = self.methods_above(first, from)?;
                self.depth -= 1;
            }
        }
        self.leave_scope(sees);
        let (mut data, mut members, first_name) = (above.data, 0, self.tree.members.len() as u32);
        if let Some(code) = code {
            members = self.end_members(name, first, &mut fields, &above_it, code)?;
            if members > 0 {
                data = Some(Data { frozen: true, order: false, eq: true, slots: false });
            }
        }
        if above.is_ordered {
            self.rest_of_order(name, base, first)?;
        }
        if let Some(function) = decorates {
            self.method_of_library("contextlib", function, Sym::CALL)?;
        }
        self.write_commands(name, base, first);
        if self.in_tuple || is_tuple {
            self.check_tuple(first, if self.in_tuple { Way::Based } else { Way::Written })?;
        }
        if let Some(call) = &call {
            self.is_only_of(call, &fields)?;
            let class = self.tree.classes.len() as u32;
            self.tree.untyped.push(Untyped { class, call: call.span, body: Some(body) });
        }
        if is_tuple {
            self.as_tuple(name, &fields)?;
        }
        let is_tuple = is_tuple || std::mem::take(&mut self.in_tuple);
        if is_tuple {
            data = Some(tuples::TUPLE);
        }
        let start = self.tree.params.len() as u32;
        let fields_list = List { start, len: fields.len() as u32 };
        self.tree.params.extend(fields);
        if let Some(data) = &mut data {
            self.data_methods(name, base, data, fields_list)?;
        }
        let is_changing = data.is_some_and(|data| data.eq && !data.frozen) && !is_tuple;
        self.end_hash(name, first, base.is_some(), is_changing)?;
        (self.class, self.class_name, self.in_protocol, self.total) = (None, None, false, None);
        self.in_tests = false;
        let is_plain = base.is_none() && like.is_none() && !is_tuple && total.is_none() && !is_protocol;
        let implied = if is_plain && !self.in_library { self.base_by_methods(first) } else { None };
        let (base, base_types) = implied.map_or((base, base_types), |(base, ty)| (Some(base), Some(ty)));
        self.tree.classes.push(Class {
            name,
            file: self.file as u32,
            base,
            base_types,
            generic: None,
            data,
            members,
            is_flag: boundary.is_some(),
            is_open: like.is_some() && members == 0,
            like: match like {
                _ if is_tuple => Like::Tuple,
                _ if total.is_some() => Like::Dict,
                like => like.unwrap_or_default(),
            },
            names: List { start: first_name, len: self.tree.members.len() as u32 - first_name },
            fields: fields_list,
            shared: List { start: self.first_shared as u32, len: (self.tree.shared.len() - self.first_shared) as u32 },
            methods: (first, self.tree.functions.len() as u32),
            is_final: above.remarks.is_final || members > 0,
            start: generic.exprs,
            end: self.tree.exprs.len() as u32,
            copy_of: None,
            kind: ClassKind::Written,
            protocol: match (is_protocol, above.is_checkable) {
                (false, _) => Protocol::No,
                (true, false) => Protocol::Plain,
                (true, true) => Protocol::Checkable,
            },
        });
        let number = self.tree.classes.len() as u32 - 1;
        self.last_defined = Some(name.sym);
        self.close(id, StmtKind::Class(number));
        self.tree.classes[number as usize].generic = self.end_generic(generic, Item::Class(number), id);
        self.tree.has_kinds |= total.is_some();
        if total.is_some() && self.tree.classes[number as usize].generic.is_some() {
            return unsupported("a `TypedDict` with type parameters is", self.tree.name_span(name));
        }
        self.end_forwarded()?;
        if like.is_some() {
            self.after_enum(name)?;
        }
        self.tell_values(number, at);
        self.tell_bases(number, at, &options)
    }

    /// The type of a value that all objects of a base share. In `limit = None`, nothing else says
    /// what this can be.
    fn declared_by_base(&self, name: Sym) -> Option<ExprId> {
        let class_of = |base: Name| self.tree.classes.iter().rfind(|class| class.name.sym == base.sym);
        let mut bases = std::iter::successors(self.base.and_then(class_of), |class| class.base.and_then(class_of));
        let shared = bases.find_map(|class| {
            let of_class = &self.tree.shared[class.shared.range()];
            of_class.iter().find(|shared| !shared.is_default && shared.name.sym == name).map(|shared| (class, shared))
        });
        shared.filter(|(class, _)| class.generic.is_none()).and_then(|(_, shared)| shared.ty)
    }

    /// What stands in the parentheses after the name of a class.
    fn base_class(&mut self, generic: &generics::Start) -> Result<Bases> {
        let mut found = Bases::default();
        if !self.eat(Kind::OpenParen) {
            return Ok(found);
        }
        while !self.is(Kind::CloseParen) {
            if let (Some(total), Kind::Assign, "total") = (&mut found.total, self.ahead.kind, self.lexer.text(self.tok))
            {
                self.advance();
                self.advance();
                *total = self.is(Kind::True);
                if !*total && !self.is(Kind::False) {
                    return self.unexpected("`True` or `False`");
                }
                self.advance();
                if !self.eat(Kind::Comma) {
                    break;
                }
                continue;
            }
            if self.ahead.kind == Kind::Assign {
                let (name, option, is_meta) = (self.tok, self.span(), self.lexer.text(self.tok) == "metaclass");
                self.advance();
                self.advance();
                let class = self.tok;
                if found.like.is_some() && self.lexer.text(name) == "boundary" {
                    found.boundary = Some(self.boundary()?);
                    if !self.eat(Kind::Comma) {
                        break;
                    }
                    continue;
                }
                if !is_meta {
                    let name = Name { sym: name.sym, at: name.lo };
                    let from = self.tree.exprs.len() as u32;
                    let value = self.expression()?;
                    found.options.push(subclassed::Given { name, value, from });
                    if !self.eat(Kind::Comma) {
                        break;
                    }
                    continue;
                }
                if !self.eat(Kind::Name) {
                    return self.unexpected("a class");
                }
                let class = self.of_module(class)?;
                if self.helper(class.sym) != Some(Helper::Meta) {
                    return unsupported("a metaclass is", option);
                }
                self.tree.abstract_classes.push(self.tree.classes.len() as u32);
                if !self.eat(Kind::Comma) {
                    break;
                }
                continue;
            }
            if self.tok.sym.is_exception() {
                self.need_prelude()?;
            }
            let first = self.tok;
            self.name("a class")?;
            let token = self.of_module(first)?;
            let mut name = Name { sym: token.sym, at: first.lo };
            if self.is(Kind::OpenParen) && self.helper(name.sym) == Some(Helper::NewNamedTuple) && found.call.is_none()
            {
                found.is_tuple = true;
                found.call = Some(self.call_of_namedtuple(name)?);
                if !self.eat(Kind::Comma) {
                    break;
                }
                continue;
            }
            let types = self.types_of_base()?;
            let helper = self.helper(name.sym);
            if matches!(self.tok.kind, Kind::Dot | Kind::OpenParen) {
                return unsupported("this base class is", self.tree.name_span(name));
            }
            let own = self.tree.classes.len() as u32;
            let is_plain = matches!(helper, None | Some(Helper::Waits(_) | Helper::View(..) | Helper::Each));
            match helper {
                Some(Helper::Base) => self.tree.bases.push((own, Base::Abc)),
                Some(Helper::Generic) => self.tree.bases.push((own, Base::Generic)),
                Some(Helper::Protocol) => self.tree.bases.push((own, Base::Protocol)),
                _ if self.tree.name(name) == "object" => self.tree.bases.push((own, Base::Object)),
                _ => {}
            }
            if let (Some(Helper::Generic | Helper::Protocol), Some(types)) = (helper, types) {
                self.order_params(generic, types);
                found.is_protocol |= helper == Some(Helper::Protocol);
            } else if helper == Some(Helper::Protocol) {
                found.is_protocol = true;
            } else if let Some(Helper::Decorates(function)) = helper {
                found.decorates = Some(function);
            } else if helper == Some(Helper::NamedTuple) {
                found.is_tuple = true;
            } else if helper == Some(Helper::TypedDict) {
                found.total.get_or_insert(true);
            } else if let Some(Helper::Enum(like)) = helper {
                self.is_enum_like(own, like, name, &mut found)?;
                self.add_kind(own, helper, first.lo, &mut found);
            } else if helper == Some(Helper::ReprEnum) {
                let like = match self.type_before_enum(own, &mut found) {
                    Some(Builtin::Int) => Like::Int { is_plain: true },
                    Some(Builtin::Str) => Like::Text { is_plain: true },
                    None if found.first.is_none() => {
                        let (title, why) = ("this always raises `TypeError`", "it needs a type before it");
                        let problem = Diagnostic::new("E0402", title, self.tree.name_span(name), why);
                        return Err(Box::new(problem.help("write `int` or `str` before it, or use `Enum`")));
                    }
                    _ => {
                        let what = "`ReprEnum` with something else than `int` or `str` before it is";
                        return unsupported(what, self.tree.name_span(name));
                    }
                };
                (found.like, found.counts) = (Some(like), true);
                self.add_kind(own, Some(Helper::Enum(Like::Nothing)), first.lo, &mut found);
            } else if let Some(Helper::Flag(like)) = helper {
                if self.type_before_enum(own, &mut found).is_some() {
                    return unsupported("another base of a flag is", self.tree.name_span(name));
                }
                let usual = if like == Like::Nothing { Boundary::Strict } else { Boundary::Keep };
                found.like = Some(like);
                found.boundary.get_or_insert(usual);
                self.add_kind(own, helper, first.lo, &mut found);
            } else if helper != Some(Helper::Base) && self.tree.name(name) != "object" {
                if let Some(Helper::Waits(kind)) = helper {
                    name.sym = self.waiting_class(kind);
                } else if let Some(class) = helper.and_then(Helper::class) {
                    name.sym = self.library_class(class)?;
                } else if token.hi == first.hi {
                    name.sym = self.meaning(first.sym);
                }
                if self.tree.classes.iter().any(|class| class.name.sym == name.sym && class.like == Like::Dict) {
                    found.total.get_or_insert(true);
                }
                if self.alias(name.sym).is_some() {
                    let what = format!("a class based on `{}`, which is a name for a type, is", self.tree.name(name));
                    return unsupported(&what, self.tree.name_span(name));
                }
                if let Some(open) = self.open_enum(name.sym) {
                    let (like, boundary, ty) = (open.like, open.boundary, open.ty);
                    self.is_enum_like(own, like, name, &mut found)?;
                    (found.boundary, found.value_type) = (found.boundary.or(boundary), found.value_type.or(ty));
                }
                if is_plain {
                    self.tree.bases.push((own, Base::Class(name, types)));
                }
                match found.first {
                    Some(_) => self.tree.more_bases.push((own, name, types)),
                    None => (found.first, found.types) = (Some(name), types),
                }
            }
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::CloseParen)?;
        if !self.in_library {
            self.built_in_bases(&mut found.first, &mut found.types)?;
        }
        Ok(found)
    }

    /// Notes that the class is an enum, whose base `name` says what its members are like.
    fn is_enum_like(&mut self, own: u32, like: Like, name: Name, found: &mut Bases) -> Result<()> {
        let plain = match self.type_before_enum(own, found) {
            None => Like::Nothing,
            Some(Builtin::Int) => Like::Int { is_plain: false },
            Some(Builtin::Str) => Like::Text { is_plain: false },
            Some(Builtin::Float) => Like::Float,
            Some(_) => return unsupported("another base of an enum is", self.tree.name_span(name)),
        };
        let mut all = [Some(plain), Some(like), found.like].into_iter().flatten().filter(|like| *like != Like::Nothing);
        let like = all.next().unwrap_or_default();
        if all.any(|other| other != like) {
            return unsupported("another base of an enum is", self.tree.name_span(name));
        }
        found.like = Some(like);
        Ok(())
    }

    /// If the program asks for `Enum` or the like as a type, that is a base of its own.
    fn add_kind(&mut self, own: u32, helper: Option<Helper>, at: u32, found: &mut Bases) {
        if self.file == Source::ENUMS || !self.files[Source::ENUMS].is_read() {
            return;
        }
        if let Some(sym) = self.kind_of_enum(helper) {
            let name = Name { sym, at };
            self.tree.bases.push((own, Base::Class(name, None)));
            match found.first {
                Some(_) => self.tree.more_bases.push((own, name, None)),
                None => found.first = Some(name),
            }
        }
    }

    /// Takes out the built-in type that the members of an enum are too, which comes right before
    /// `Enum`. Other bases before that are classes with methods.
    fn type_before_enum(&mut self, own: u32, found: &mut Bases) -> Option<Builtin> {
        let last = self.tree.more_bases.last().filter(|base| base.0 == own).map(|base| base.1);
        let plain = last.or(found.first)?.sym.builtin()?;
        match last {
            Some(_) => _ = self.tree.more_bases.pop(),
            None => found.first = None,
        }
        self.tree.bases.pop();
        Some(plain)
    }

    /// A line in the body of a class, on which several members can stand.
    fn members_on_line(&mut self, body: &mut Body, fields: &mut Vec<Param>, given: &mut Option<Given>) -> Result<()> {
        loop {
            self.note_line(body);
            self.member(fields, given)?;
            let between = Token { lo: self.last, hi: self.tok.lo, ..self.tok };
            if !self.is(Kind::Semicolon) || self.lexer.text(between).contains('\n') {
                return Ok(());
            }
            self.advance();
            match self.tok.kind {
                Kind::Newline | Kind::End => return self.end_of_line(),
                Kind::Def | Kind::Async | Kind::At | Kind::Class => {
                    return self.unexpected("a statement without a block");
                }
                _ => {}
            }
        }
    }

    /// Leaves a `;` to what reads the line.
    pub(super) fn end_of_member(&mut self) -> Result<()> {
        if self.is(Kind::Semicolon) { Ok(()) } else { self.end_of_line() }
    }

    /// Something in the body of a class. `given` is how a call gives the next attributes, if it
    /// is a data class.
    fn member(&mut self, fields: &mut Vec<Param>, given: &mut Option<Given>) -> Result<()> {
        if let (Some(total), false) = (self.total, matches!(self.tok.kind, Kind::Pass | Kind::Str | Kind::Ellipsis)) {
            return self.key_of_dict(fields, total);
        }
        if let Some(nested) = self.nested_here() {
            return self.pass_nested(nested);
        }
        if self.pass_init()? {
            return Ok(());
        }
        match self.tok.kind {
            Kind::Def => return self.function(Above::default()),
            Kind::Async if self.ahead.kind == Kind::Def => return self.async_statement(Above::default()),
            Kind::At => return self.decorated(),
            Kind::Pass | Kind::Str | Kind::Ellipsis => {
                self.simple()?;
                return self.end_of_member();
            }
            Kind::Name if matches!(self.ahead.kind, Kind::Colon | Kind::Assign) => {
                if self.members.is_some() && self.lexer.text(self.tok) == "_value_" && self.ahead.kind == Kind::Colon {
                    return self.enum_value_type();
                }
                if !self.in_library && self.tok.sym == Sym::DUNDER_QUALNAME {
                    return unsupported("giving a class another `__qualname__` is", self.span());
                }
            }
            _ => return unsupported("this in the body of a class is", self.span()),
        }
        if self.is_without_slots() {
            while !matches!(self.tok.kind, Kind::Newline | Kind::End | Kind::Semicolon) {
                self.advance();
            }
            return self.end_of_member();
        }
        let mut name = self.name("an attribute")?;
        let text = self.tree.name(name);
        if self.in_library && (!text.ends_with("__") || text == "__replace__") {
            name.sym = self.private(name.sym);
        }
        let shared = self.tree.shared[self.first_shared..].iter().filter(|s| !s.is_default);
        let passed = self.passed_on.iter().filter(|passed| Some(passed.class) == self.class);
        let own = fields.iter().chain(passed.map(|passed| &passed.param)).map(|f| f.name);
        let same = own.chain(shared.map(|s| s.name)).find(|n| n.sym == name.sym);
        if let Some(same) = same {
            let title = format!("two attributes are named `{}`", self.tree.name(name));
            let problem = Diagnostic::new("E0304", title, self.tree.name_span(name), "");
            return Err(Box::new(problem.also(self.tree.name_span(same), "the first one")));
        }
        self.check_replaces(name, None)?;
        if self.members.is_some() && self.is(Kind::Assign) && !self.is_no_member() {
            return self.enum_member(name);
        }
        let (mut is_shared, mut is_of_class, mut is_passed) = (true, false, false);
        let ty = if self.eat(Kind::Colon) {
            is_shared = given.is_none();
            if self.is(Kind::Name) {
                match self.helper(self.tok.sym) {
                    Some(Helper::ClassVar) => {
                        if given.is_some() {
                            self.leaves_out_of_table(name)?;
                        }
                        (is_shared, is_of_class) = (true, true);
                    }
                    Some(Helper::InitVar) => is_passed = given.is_some(),
                    Some(Helper::Final) if self.ahead.kind == Kind::Assign => _ = self.advance(),
                    Some(Helper::ByName) if given.is_some() => {
                        self.advance();
                        *given = Some(Given::ByName);
                        return self.end_of_member();
                    }
                    _ => {}
                }
            }
            match self.tok.kind {
                Kind::Assign => None,
                _ if is_passed => Some(self.passed_type()?),
                _ => Some(self.annotation()?),
            }
        } else {
            None
        };
        let mut field = Param { name, ty, default: None, given: given.unwrap_or_default() };
        if !is_shared && self.eat(Kind::Assign) {
            self.default_of_field(&mut field)?;
        } else if self.eat(Kind::Assign) {
            if ty.is_none() && self.is(Kind::Name) && self.helper(self.tok.sym) == Some(Helper::PartialMethod) {
                return self.partial_method(name);
            }
            if self.members.is_some() && ty.is_none() {
                self.advance();
            }
            let ty = ty.or_else(|| self.declared_by_base(name.sym));
            return self.shared_value(name, ty);
        } else if let (true, Some(ty)) = (is_of_class, ty) {
            // Something gives it a value later.
            let id = self.open();
            let target = Name { sym: self.tree.symbols.fresh(self.tree.name(name)), at: name.at };
            self.close(id, StmtKind::Declare { target, ty, value: None });
            let (value, from) = (ExprId::PLACEHOLDER, self.tree.exprs.len() as u32);
            let ty = Some(ty);
            self.tree.shared.push(Shared { is_default: false, name, target, ty, value, is_tuple: false, from });
            return self.end_of_member();
        }
        if is_passed {
            self.pass_on(field, fields.len())?;
            return self.end_of_member();
        }
        self.has_options |= field.given != Given::ByPlaceOrName;
        if let Some(value) = field.default {
            self.show_default(name.sym, value);
        }
        fields.push(field);
        self.end_of_member()
    }

    /// `year: int` or `rating: NotRequired[float]` in a `TypedDict`
    fn key_of_dict(&mut self, fields: &mut Vec<Param>, mut is_required: bool) -> Result<()> {
        if !self.is(Kind::Name) || self.ahead.kind != Kind::Colon {
            return fail("a `TypedDict` only says which keys there are, such as `name: str`", self.span(), "");
        }
        let name = self.name("a key")?;
        if let Some(same) = fields.iter().find(|field| field.name.sym == name.sym) {
            let title = format!("two keys are named `{}`", self.tree.name(name));
            let problem = Diagnostic::new("E0304", title, self.tree.name_span(name), "");
            return Err(Box::new(problem.also(self.tree.name_span(same.name), "the first one")));
        }
        self.advance();
        let mut around = 0;
        while let (Some(Helper::Key(says)), Kind::OpenBracket) = (self.helper(self.tok.sym), self.ahead.kind) {
            self.advance();
            self.advance();
            is_required = says.unwrap_or(is_required);
            around += 1;
        }
        let ty = Some(self.annotation()?);
        for _ in 0..around {
            self.expect(Kind::CloseBracket)?;
        }
        if self.is(Kind::Assign) {
            return fail("a key of a `TypedDict` has no default", self.span(), "");
        }
        let given = if is_required { Given::ByPlaceOrName } else { Given::Never };
        fields.push(Param { name, ty, default: None, given });
        self.end_of_member()
    }

    /// The value of something that all objects of a class share.
    fn shared_value(&mut self, name: Name, ty: Option<ExprId>) -> Result<()> {
        if self.takes_hash(name, ty)? {
            return Ok(());
        }
        if ty.is_none() && self.made_property(name)? {
            return self.end_of_member();
        }
        if ty.is_none() && self.is(Kind::Name) && matches!(self.ahead.kind, Kind::Newline | Kind::Semicolon | Kind::End)
        {
            let (class, method) = (self.class, self.tok.sym);
            let is_it = |f: &Function| f.class == class && f.name.sym == method;
            if self.tree.functions.iter().rev().any(is_it) {
                self.tree.same_methods.push((class.unwrap_or_default(), name, method));
                self.advance();
                return self.end_of_member();
            }
        }
        // It is a variable like those of the module, but under a name that nobody can use.
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = name.at;
        let from = self.tree.exprs.len() as u32;
        let named = self.tree.named.len();
        let value = self.expression_list()?;
        if self.is(Kind::Assign) {
            return unsupported("setting several attributes at once is", self.span());
        }
        if let Some(&set) = self.tree.named.get(named) {
            return unsupported("`:=` next to the attributes of a class is", self.tree.span(set));
        }
        let target = Name { sym: self.tree.symbols.fresh(self.tree.name(name)), at: name.at };
        self.close(
            id,
            match ty {
                Some(ty) => StmtKind::Declare { target, ty, value: Some(value) },
                None => StmtKind::Assign { target, value },
            },
        );
        self.tree.shared.push(Shared { is_default: false, name, target, ty, value, is_tuple: false, from });
        self.show_variable(name.sym, target.sym);
        self.end_of_member()
    }

    /// The default of a parameter or an attribute. Python computes it once, where the
    /// function or the class is defined.
    pub(super) fn default(&mut self, name: Name, ty: Option<ExprId>, is_outside: bool) -> Result<ExprId> {
        let from = self.tree.exprs.len() as u32;
        let value = self.default_value(is_outside)?;
        self.kept_default(name, ty, value, from)
    }

    /// The same for a value that was read, with its first expression.
    pub(super) fn kept_default(&mut self, name: Name, ty: Option<ExprId>, value: ExprId, from: u32) -> Result<ExprId> {
        if self.is_plain(value) {
            return Ok(value);
        }
        let mut is_tuple = false;
        if let Expr::Tuple(items) = self.tree[value]
            && ty.is_some_and(|ty| self.takes_sequence(ty))
        {
            is_tuple = true;
            self.tree.exprs[value.index()] = Expr::List(items);
            if items.len == 0 && ty.is_some_and(|ty| self.tree.mentions(ty, &self.type_params)) {
                // Nobody can add anything to it either, and it has another type each time.
                return Ok(value);
            }
        }
        let span = self.tree.span(value);
        let id = self.open();
        self.tree.stmt_spans[id.0 as usize].lo = span.lo;
        let target = Name { sym: self.tree.symbols.fresh(self.tree.name(name)), at: name.at };
        self.close(
            id,
            match ty {
                Some(ty) => StmtKind::Declare { target, ty, value: Some(value) },
                None => StmtKind::Assign { target, value },
            },
        );
        self.tree.shared.push(Shared { is_default: true, name, target, ty, value, is_tuple, from });
        Ok(self.add(Expr::Name(target.sym), span.lo))
    }

    /// Whether a value is the same each time, and nobody can change it.
    pub(super) fn is_plain(&self, value: ExprId) -> bool {
        let inner = if let Expr::Unary(UnaryOp::Neg, inner) = self.tree[value] { inner } else { value };
        match self.tree[inner] {
            Expr::Int(_) | Expr::HugeInt(_) | Expr::Float(_) => true,
            Expr::Bool(_) | Expr::NoneValue | Expr::Str(_) | Expr::Place => inner == value,
            _ => false,
        }
    }

    /// Whether a parameter of this type takes more than a list.
    fn takes_sequence(&self, ty: ExprId) -> bool {
        match self.tree[ty] {
            Expr::Binary(BinaryOp::Or, left, right) => self.takes_sequence(left) || self.takes_sequence(right),
            Expr::Item { object, .. } => {
                matches!(self.tree[object], Expr::Name(Sym::ITERABLE | Sym::COLLECTION | Sym::SEQUENCE))
            }
            _ => false,
        }
    }

    /// The value of an attribute in a data class, or `field(...)`.
    pub(super) fn default_of_field(&mut self, field: &mut Param) -> Result<()> {
        if self.is(Kind::Name)
            && let Some(Helper::Field) = self.helper(self.tok.sym)
            && self.ahead.kind == Kind::OpenParen
        {
            return self.field_options(field);
        }
        field.default = Some(self.default(field.name, field.ty, false)?);
        Ok(())
    }

    /// `field(default_factory=list, compare=False)`, for an attribute.
    fn field_options(&mut self, field: &mut Param) -> Result<()> {
        self.advance();
        self.expect(Kind::OpenParen)?;
        let mut options = Options { is_by_name: field.given == Given::ByName, ..Options::USUAL };
        while !self.is(Kind::CloseParen) {
            let name = self.name("an option")?;
            let name_at = name.at;
            self.expect(Kind::Assign)?;
            match self.tree.name(name) {
                "default" => field.default = Some(self.default(field.name, field.ty, false)?),
                "default_factory" => field.default = Some(self.factory(field)?),
                "metadata" | "hash" | "doc" if self.eat(Kind::NoneValue) => {}
                "metadata" => {
                    let [text, any] = [Sym::of(Builtin::Str), Sym::ANY].map(|name| self.add(Expr::Name(name), name_at));
                    let ty = self.type_with(Builtin::Dict, &[text, any], name_at);
                    self.has_any = true;
                    let value = self.default(field.name, Some(ty), false)?;
                    if !matches!(self.tree[value], Expr::Name(_)) {
                        let title = "the `metadata` of a field has to be a dictionary";
                        return Err(Box::new(Diagnostic::new("E0201", title, self.tree.span(value), "")));
                    }
                    options.metadata = Some(value);
                }
                "doc" => options.doc = Some(self.default(field.name, None, false)?),
                text => {
                    let is_on = match self.tok.kind {
                        Kind::True => true,
                        Kind::False => false,
                        _ => {
                            return unsupported(
                                &format!("the option `{text}` of `field` is"),
                                self.tree.name_span(name),
                            );
                        }
                    };
                    match (text, is_on) {
                        ("init", true) => {}
                        ("init", false) => field.given = Given::Never,
                        ("kw_only", on) => {
                            options.is_by_name = on;
                            if field.given != Given::Never {
                                field.given = if on { Given::ByName } else { Given::ByPlaceOrName };
                            }
                        }
                        ("hash", on) => options.is_hashed = Some(on),
                        ("repr", on) => options.is_shown = on,
                        ("compare", on) => options.is_compared = on,
                        _ => {
                            return unsupported(
                                &format!("the option `{text}` of `field` is"),
                                self.tree.name_span(name),
                            );
                        }
                    }
                    self.advance();
                }
            }
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        if options != Options::USUAL {
            self.options.push((self.class.expect("it is being read"), field.name.sym, options));
            self.has_options = true;
        }
        self.expect(Kind::CloseParen)?;
        Ok(())
    }

    /// What makes a default for each object: a function of its own, and a call of it.
    fn factory(&mut self, field: &Param) -> Result<ExprId> {
        let lo = self.tok.lo;
        let mut exprs = self.tree.exprs.len() as u32;
        let mut made = None;
        if !self.is(Kind::Lambda) {
            let value = self.default_value(false)?;
            made = Some(if self.is_class_or_function(value) {
                value
            } else {
                // Python computes it once, and calls what it was then for each object.
                let kept = self.kept_default(field.name, None, value, exprs)?;
                exprs = kept.index() as u32;
                kept
            });
        }
        let name = Name { sym: self.tree.symbols.fresh("<lambda>"), at: lo };
        let (id, stmt) = (self.open(), self.open());
        let value = match made {
            None => {
                self.advance();
                self.expect(Kind::Colon)?;
                self.lambda_value()?
            }
            Some(made) if let Expr::Name(callee) = self.tree[made] => {
                let args = List { start: self.tree.args.len() as u32, len: 0 };
                self.tree.exprs[made.index()] = Expr::Call { callee, args };
                made
            }
            Some(made) => {
                let args = List { start: self.tree.args.len() as u32, len: 1 };
                self.tree.args.push(Arg { name: None, value: made });
                let call = self.add(Expr::Apply(args), lo);
                if self.takes_types(made) {
                    self.tree.call_with_types(call);
                }
                call
            }
        };
        self.close(stmt, StmtKind::Return(Some(value)));
        self.close(id, StmtKind::Def(self.tree.functions.len() as u32));
        self.tree.functions.push(Function {
            name,
            params: List { start: self.tree.params.len() as u32, len: 0 },
            returns: field.ty,
            header: self.tree.span(value),
            body: (stmt, self.next_stmt()),
            exprs: (exprs, self.tree.exprs.len() as u32),
            ..NO_FUNCTION
        });
        let args = List { start: self.tree.args.len() as u32, len: 0 };
        Ok(self.add(Expr::Call { callee: name.sym, args }, lo))
    }

    /// Whether this names a class or a function, maybe with types for it, and so means the same later.
    fn is_class_or_function(&self, value: ExprId) -> bool {
        match self.tree[value] {
            Expr::Name(name) => {
                name.is_shared()
                    || self.tree.classes.iter().any(|class| class.name.sym == name)
                    || self.tree.functions.iter().any(|function| function.class.is_none() && function.name.sym == name)
            }
            Expr::Item { object, .. } => self.takes_types(object),
            _ => false,
        }
    }
}
