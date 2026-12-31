//! Names as numbers. Each different name is stored once, so comparing two names or
//! looking one up is a comparison of integers.

use crate::token::KEYWORDS;
use crate::tree::{BinaryOp, CompareOp, UnaryOp};

/// A name, as a number.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Sym(pub u32);

macro_rules! builtins {
    ($($builtin:ident = $name:literal),* $(,)?) => {
        /// The built-in functions that Typhon can compile.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        #[repr(u8)]
        pub enum Builtin { $($builtin),* }

        impl Builtin {
            pub const ALL: &[Builtin] = &[$(Builtin::$builtin),*];

            pub fn name(self) -> &'static str {
                match self { $(Builtin::$builtin => $name),* }
            }
        }
    };
}

builtins! {
    Abs = "abs", All = "all", Any = "any", Ascii = "ascii", Bin = "bin", Bool = "bool", Chr = "chr",
    Dict = "dict", Enumerate = "enumerate", Float = "float", Format = "format", Hash = "hash", Hex = "hex", Input = "input", Int = "int", Iter = "iter",
    IsInstance = "isinstance", Len = "len", List = "list", Max = "max", Min = "min", Next = "next", Oct = "oct", Ord = "ord", Print = "print",
    // `type(value).__name__`
    Named = "type().__name__",
    // `issubclass(kind, classes)` for a class that is only known while running
    Below = "issubclass()",
    Range = "range", Repr = "repr", Reversed = "reversed", Round = "round", Set = "set", Sorted = "sorted", Str = "str",
    Sum = "sum", Super = "super", Tuple = "tuple", Type = "type", Zip = "zip",
    Bytes = "bytes", ByteArray = "bytearray",
    // What a generator expression does with the first thing it goes over
    Begin = "iter()",
    // `cast(type, value)` from `typing`
    Cast = "typing.cast",
    AssertType = "typing.assert_type",
    Id = "id",
    // `callable(value)` is `isinstance(value, callable)`
    Callable = "callable",
}

/// Real Python names that this version can't compile yet.
pub const LATER: [&str; 17] = [
    "__name__",
    "getattr",
    "hasattr",
    "setattr",
    "delattr",
    "__import__",
    "help",
    "copyright",
    "credits",
    "license",
    "issubclass",
    "property",
    "classmethod",
    "staticmethod",
    "NotImplemented",
    "__debug__",
    "__builtins__",
];

impl Sym {
    /// The names of the methods in the library with which code waits, of the one that makes a group
    /// of exceptions, and of the one that fills a copy. The space at the end tells them apart from everything that a program can
    /// write.
    pub const OF_LIBRARY: [Sym; 25] = [
        Sym::START_GROUP,
        Sym::GO_ON,
        Sym::BEGIN,
        Sym::HAND_ON,
        Sym::RUN,
        Sym::MUST_WAIT,
        Sym::ADD_WAITER,
        Sym::PROBLEM,
        Sym::CANCEL,
        Sym::WAS_CANCELLED,
        Sym::DROP_WAITER,
        Sym::FINAL_VALUE,
        Sym::SEND,
        Sym::IS_OVER,
        Sym::GIVE_UP,
        Sym::LET_GO,
        Sym::IS_FUTURE,
        Sym::IS_COROUTINE,
        Sym::FILLED,
        Sym::KEPT,
        Sym::KEPT_ITER,
        Sym::KEPT_REVERSED,
        Sym::KEPT_KEYS,
        Sym::KEPT_VALUES,
        Sym::KEPT_ITEMS,
    ];

    /// Built-in functions come right after the keywords, in the order of [`Builtin::ALL`].
    pub fn builtin(self) -> Option<Builtin> {
        Builtin::ALL.get((self.0 as usize).wrapping_sub(KEYWORDS.len())).copied()
    }

    pub const TYPE: Sym = Sym::of(Builtin::Type);

    pub const fn of(builtin: Builtin) -> Sym {
        Sym(KEYWORDS.len() as u32 + builtin as u32)
    }

    /// Which method an operator between two values stands for.
    pub const fn binary(op: BinaryOp, side: Side) -> Sym {
        Sym(Sym::ADD.0 + 3 * op as u32 + side as u32)
    }

    /// The same for a comparison with an order, `==` or `!=`.
    pub const fn comparison(op: CompareOp) -> Sym {
        Sym(Sym::EQ.0 + op as u32)
    }

    /// The methods that the sides of a comparison can have for it.
    pub fn comparison_methods(op: CompareOp) -> [Sym; 2] {
        match op {
            CompareOp::In | CompareOp::NotIn => [Sym::CONTAINS; 2],
            CompareOp::Lt | CompareOp::Le | CompareOp::Gt | CompareOp::Ge => {
                [Sym::comparison(op), Sym::comparison(op.turned())]
            }
            _ => [Sym::EQ, Sym::NE],
        }
    }

    /// The name of the method behind an operator with one side, other than `not`.
    pub const fn unary(op: UnaryOp) -> Sym {
        match op {
            UnaryOp::Neg => Sym::NEG,
            UnaryOp::Pos => Sym::POS,
            _ => Sym::INVERT,
        }
    }

    /// The method that `len`, `abs`, `int` or `float` asks.
    pub const fn asked_by(function: Builtin) -> Sym {
        match function {
            Builtin::Len => Sym::LEN,
            Builtin::Abs => Sym::ABS,
            Builtin::Int => Sym::INT,
            _ => Sym::FLOAT,
        }
    }

    /// Whether the compiler knows this name, which is the same in every file.
    #[inline]
    pub fn has_meaning(self) -> bool {
        (self.0 as usize) < KEYWORDS.len() + Builtin::ALL.len() + Sym::FIRST.len()
    }

    /// Whether Python has something under this name everywhere.
    #[inline]
    pub fn is_shared(self) -> bool {
        self.has_meaning() && !matches!(self, Sym::MATCH | Sym::NAME | Sym::VALUE | Sym::REPLACE)
    }

    /// Whether this is a type of Python's own, which it stays where a type is written down,
    /// even next to a variable with that name.
    pub fn is_type(self) -> bool {
        use Builtin::*;
        let is_type =
            |builtin| matches!(builtin, Bool | ByteArray | Bytes | Dict | Float | Int | List | Set | Str | Tuple);
        self == Sym::OBJECT || self.builtin().is_some_and(is_type)
    }

    /// The built-in type that an abstract one with changes or for sets usually is.
    pub fn concrete(self) -> Option<Sym> {
        Some(Sym::of(match self {
            Sym::MUTABLE_SEQUENCE => Builtin::List,
            Sym::MUTABLE_MAPPING => Builtin::Dict,
            Sym::MUTABLE_SET | Sym::ABSTRACT_SET => Builtin::Set,
            _ => return None,
        }))
    }

    /// Whether a class of the prelude has this name.
    #[inline]
    pub fn is_exception(self) -> bool {
        (Sym::BASE_EXCEPTION.0..=Sym::USER_WARNING.0).contains(&self.0)
    }

    pub fn is_comparison(self) -> bool {
        (Sym::EQ.0..Sym::EQ.0 + 6).contains(&self.0)
    }

    pub fn is_operator(self) -> bool {
        self.is_comparison() || (Sym::ADD.0..=Sym::CHANGE_DIVMOD.0).contains(&self.0)
    }
}

/// Which side of an operator has the method.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Side {
    Left,
    Right,
    /// `a += b`
    Both,
}

impl Side {
    pub const ALL: [Side; 3] = [Side::Left, Side::Right, Side::Both];
}

macro_rules! names {
    ($($constant:ident = $name:literal),* $(,)?) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
        #[repr(u32)]
        enum Place { $($constant),* }

        /// Names that mean something to the compiler.
        impl Sym {
            $(pub const $constant: Sym = Sym((KEYWORDS.len() + Builtin::ALL.len()) as u32 + Place::$constant as u32);)*
            const FIRST: &[&str] = &[$($name),*];
        }
    };
}

names! {
    DUNDER_NAME = "__name__", DUNDER_QUALNAME = "__qualname__", DUNDER_MODULE = "__module__", DUNDER_CLASS = "__class__", DUNDER_DICT = "__dict__", MATCH = "match", OBJECT = "object",
    OPEN = "open", BREAKPOINT = "breakpoint", ELLIPSIS = "Ellipsis", EVAL = "eval", EXEC = "exec", COMPILE = "compile", LOCALS = "locals", GLOBALS = "globals", VARS = "vars", DIR = "dir", LEAVE = "exit", QUIT = "quit", DUNDER_FILE = "__file__", DUNDER_DOC = "__doc__",
    DUNDER_PLACE = "__place__",
    // What a program can't write, so that it isn't any other function with that name.
    SYS_EXIT = "sys.exit",
    // The method that makes a plain tuple of a `NamedTuple`.
    AS_PLAIN = "object.plain",
    // The same for a class with a built-in type as its base.
    BASED = "object.based",
    // `replace` from `dataclasses`, and the same for a `NamedTuple`.
    REPLACED = "dataclasses.replace", REPLACE = "_replace",
    // What every member of an enum has.
    NAME = "name", VALUE = "value",
    // How the library makes a group of exceptions, and whether that was of a list or a tuple.
    START_GROUP = "_start_group ", FORM = "_form",
    // The name of an argument that is a dictionary with several.
    OTHERS = "**",
    ITERABLE = "typing.Iterable", COLLECTION = "typing.Collection", SEQUENCE = "typing.Sequence",
    MAPPING = "typing.Mapping", MUTABLE_SEQUENCE = "typing.MutableSequence", MUTABLE_MAPPING = "typing.MutableMapping",
    MUTABLE_SET = "typing.MutableSet", ABSTRACT_SET = "typing.AbstractSet", CALLABLE = "typing.Callable", ANY = "typing.Any",
    LITERAL = "typing.Literal",
    CONCATENATE = "typing.Concatenate", TYPE_GUARD = "typing.TypeGuard",
    TYPE_IS = "typing.TypeIs",
    NOT_IMPLEMENTED = "NotImplemented", DUNDER_INIT = "__init__", POST_INIT = "__post_init__",
    STR = "__str__", REPR = "__repr__", HASH = "__hash__", BOOL = "__bool__", LEN = "__len__", INT = "__int__",
    FLOAT = "__float__", COMPLEX = "__complex__", ABS = "__abs__", NEG = "__neg__", POS = "__pos__", INVERT = "__invert__",
    CONTAINS = "__contains__", GET_ITEM = "__getitem__", SET_ITEM = "__setitem__", DELETE_ITEM = "__delitem__", MISSING_ITEM = "__missing__",
    CALL = "__call__", ENTER = "__enter__", EXIT = "__exit__", ITER = "__iter__", REVERSED = "__reversed__", NEXT = "__next__",
    AWAIT = "__await__", ASYNC_ENTER = "__aenter__", ASYNC_EXIT = "__aexit__", ASYNC_ITER = "__aiter__",
    ASYNC_NEXT = "__anext__", GO_ON = "_go_on ", BEGIN = "_begin ", HAND_ON = "_hand_on ", RUN = "_run ",
    MUST_WAIT = "_must_wait ", ADD_WAITER = "_add_waiter ", PROBLEM = "_problem ", CANCEL = "_cancel ",
    WAS_CANCELLED = "_was_cancelled ", DROP_WAITER = "_drop_waiter ", FINAL_VALUE = "_value ",
    SEND = "_send ", IS_OVER = "_is_over ", GIVE_UP = "_give_up ", LET_GO = "_let_go ", IS_FUTURE = "_is_future ", IS_COROUTINE = "_is_coroutine ",
    FILLED = "_filled ",
    // What an object goes over, and what its methods do where a program keeps what they return.
    KEPT = "_kept ", KEPT_ITER = "_kept_iter ", KEPT_REVERSED = "_kept_reversed ", KEPT_KEYS = "_kept_keys ",
    KEPT_VALUES = "_kept_values ", KEPT_ITEMS = "_kept_items ",
    GET_ATTR = "__getattr__", GET_ATTRIBUTE = "__getattribute__", SET_ATTR = "__setattr__", DELETE_ATTR = "__delattr__",
    GET = "__get__", SET = "__set__", DELETE = "__delete__", SET_NAME = "__set_name__",
    FSPATH = "__fspath__", FORMAT = "__format__",
    ROUND = "__round__", FLOOR = "__floor__", CEIL = "__ceil__", TRUNC = "__trunc__",
    BYTES = "__bytes__", BUFFER = "__buffer__", INDEX = "__index__", LENGTH_HINT = "__length_hint__", OWN_DIR = "__dir__",
    NEW = "__new__", DEL = "__del__", INIT_SUBCLASS = "__init_subclass__", CLASS_GETITEM = "__class_getitem__",
    // In the order of `CompareOp`.
    EQ = "__eq__", NE = "__ne__", LT = "__lt__", LE = "__le__", GT = "__gt__", GE = "__ge__",
    // In the order of `BinaryOp`, and for each of them in the order of `Side`.
    ADD = "__add__", RIGHT_ADD = "__radd__", CHANGE_ADD = "__iadd__",
    SUB = "__sub__", RIGHT_SUB = "__rsub__", CHANGE_SUB = "__isub__",
    MUL = "__mul__", RIGHT_MUL = "__rmul__", CHANGE_MUL = "__imul__",
    DIV = "__truediv__", RIGHT_DIV = "__rtruediv__", CHANGE_DIV = "__itruediv__",
    FLOOR_DIV = "__floordiv__", RIGHT_FLOOR_DIV = "__rfloordiv__", CHANGE_FLOOR_DIV = "__ifloordiv__",
    MOD = "__mod__", RIGHT_MOD = "__rmod__", CHANGE_MOD = "__imod__",
    POW = "__pow__", RIGHT_POW = "__rpow__", CHANGE_POW = "__ipow__",
    AND = "__and__", RIGHT_AND = "__rand__", CHANGE_AND = "__iand__",
    OR = "__or__", RIGHT_OR = "__ror__", CHANGE_OR = "__ior__",
    XOR = "__xor__", RIGHT_XOR = "__rxor__", CHANGE_XOR = "__ixor__",
    SHL = "__lshift__", RIGHT_SHL = "__rlshift__", CHANGE_SHL = "__ilshift__",
    SHR = "__rshift__", RIGHT_SHR = "__rrshift__", CHANGE_SHR = "__irshift__",
    MAT_MUL = "__matmul__", RIGHT_MAT_MUL = "__rmatmul__", CHANGE_MAT_MUL = "__imatmul__",
    // The last one doesn't exist in Python.
    DIVMOD = "__divmod__", RIGHT_DIVMOD = "__rdivmod__", CHANGE_DIVMOD = "__idivmod__ ",
    // The classes of the prelude, in the same order.
    BASE_EXCEPTION = "BaseException", EXCEPTION = "Exception", KEYBOARD_INTERRUPT = "KeyboardInterrupt",
    GENERATOR_EXIT = "GeneratorExit", ARITHMETIC_ERROR = "ArithmeticError",
    FLOATING_POINT_ERROR = "FloatingPointError", OVERFLOW_ERROR = "OverflowError",
    ZERO_DIVISION_ERROR = "ZeroDivisionError", ASSERTION_ERROR = "AssertionError",
    ATTRIBUTE_ERROR = "AttributeError", BUFFER_ERROR = "BufferError", EOF_ERROR = "EOFError",
    IMPORT_ERROR = "ImportError", MODULE_NOT_FOUND_ERROR = "ModuleNotFoundError",
    IMPORT_CYCLE_ERROR = "ImportCycleError", LOOKUP_ERROR = "LookupError",
    INDEX_ERROR = "IndexError", KEY_ERROR = "KeyError", MEMORY_ERROR = "MemoryError", NAME_ERROR = "NameError",
    UNBOUND_LOCAL_ERROR = "UnboundLocalError", OS_ERROR = "OSError", BLOCKING_IO_ERROR = "BlockingIOError",
    CHILD_PROCESS_ERROR = "ChildProcessError", CONNECTION_ERROR = "ConnectionError",
    BROKEN_PIPE_ERROR = "BrokenPipeError", CONNECTION_ABORTED_ERROR = "ConnectionAbortedError",
    CONNECTION_REFUSED_ERROR = "ConnectionRefusedError", CONNECTION_RESET_ERROR = "ConnectionResetError",
    FILE_EXISTS_ERROR = "FileExistsError", FILE_NOT_FOUND_ERROR = "FileNotFoundError",
    INTERRUPTED_ERROR = "InterruptedError", IS_A_DIRECTORY_ERROR = "IsADirectoryError",
    NOT_A_DIRECTORY_ERROR = "NotADirectoryError", PERMISSION_ERROR = "PermissionError",
    PROCESS_LOOKUP_ERROR = "ProcessLookupError", TIMEOUT_ERROR = "TimeoutError", REFERENCE_ERROR = "ReferenceError",
    RUNTIME_ERROR = "RuntimeError", NOT_IMPLEMENTED_ERROR = "NotImplementedError",
    PYTHON_FINALIZATION_ERROR = "PythonFinalizationError",
    RECURSION_ERROR = "RecursionError", STOP_ITERATION = "StopIteration", SYSTEM_EXIT = "SystemExit",
    STOP_ASYNC_ITERATION = "StopAsyncIteration", SYNTAX_ERROR = "SyntaxError",
    INDENTATION_ERROR = "IndentationError", TAB_ERROR = "TabError", SYSTEM_ERROR = "SystemError",
    TYPE_ERROR = "TypeError", VALUE_ERROR = "ValueError", UNICODE_ERROR = "UnicodeError",
    UNICODE_DECODE_ERROR = "UnicodeDecodeError", UNICODE_ENCODE_ERROR = "UnicodeEncodeError",
    UNICODE_TRANSLATE_ERROR = "UnicodeTranslateError", WARNING = "Warning",
    DEPRECATION_WARNING = "DeprecationWarning", FUTURE_WARNING = "FutureWarning", RUNTIME_WARNING = "RuntimeWarning",
    BYTES_WARNING = "BytesWarning", ENCODING_WARNING = "EncodingWarning", IMPORT_WARNING = "ImportWarning",
    PENDING_DEPRECATION_WARNING = "PendingDeprecationWarning", RESOURCE_WARNING = "ResourceWarning",
    SYNTAX_WARNING = "SyntaxWarning", UNICODE_WARNING = "UnicodeWarning", USER_WARNING = "UserWarning",
}

/// One place in the table. The first 8 letters are kept right here, so most lookups
/// touch nothing else.
#[derive(Clone, Copy, Default)]
struct Slot {
    start: u64,
    len: u32,
    /// The symbol plus one. Zero means the slot is free.
    sym: u32,
}

pub struct Symbols<'a> {
    names: Vec<&'a str>,
    /// Always a power of two in size, and at most half full.
    table: Vec<Slot>,
}

/// Mixes 8 letters into a hash. The multiplier is 2 ** 64 divided by the golden ratio,
/// which spreads nearby values far apart.
#[inline]
pub fn mix(hash: u64, word: u64) -> u64 {
    (hash.rotate_left(26) ^ word).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// The first 8 bytes of a name as one number, and its hash.
fn digest(name: &str) -> (u64, u64) {
    let (mut hash, mut start) = (0, 0);
    for (i, piece) in name.as_bytes().chunks(8).enumerate() {
        let word = piece.iter().rev().fold(0, |word, b| word << 8 | *b as u64);
        hash = mix(hash, word);
        start = if i == 0 { word } else { start };
    }
    (start, hash)
}

impl<'a> Symbols<'a> {
    pub fn new(expected: usize) -> Symbols<'a> {
        let size = (expected * 2).max(256).next_power_of_two();
        let mut symbols = Symbols { names: Vec::with_capacity(size / 2), table: vec![Slot::default(); size] };
        let builtins = Builtin::ALL.iter().map(|b| b.name());
        for name in KEYWORDS.iter().map(|k| k.0).chain(builtins).chain(Sym::FIRST.iter().copied()) {
            let (start, hash) = digest(name);
            symbols.intern(name, start, hash);
        }
        symbols
    }

    /// The number for a name. `start` is its first 8 bytes, padded with zeros.
    #[inline]
    pub fn intern(&mut self, name: &'a str, start: u64, hash: u64) -> Sym {
        let mask = self.table.len() - 1;
        let mut at = (hash >> 32) as usize & mask;
        loop {
            let slot = self.table[at];
            if slot.sym == 0 {
                return self.add(name, start, at);
            }
            if slot.start == start
                && slot.len == name.len() as u32
                && (name.len() <= 8 || self.names[slot.sym as usize - 1] == name)
            {
                return Sym(slot.sym - 1);
            }
            at = (at + 1) & mask;
        }
    }

    #[cold]
    fn add(&mut self, name: &'a str, start: u64, at: usize) -> Sym {
        if matches!(name, "IOError" | "EnvironmentError") {
            // Python kept these names from before they were the same.
            return Sym::OS_ERROR;
        }
        self.names.push(name);
        let sym = self.names.len() as u32;
        self.table[at] = Slot { start, len: name.len() as u32, sym };
        if self.names.len() * 2 > self.table.len() {
            self.grow();
        }
        Sym(sym - 1)
    }

    /// The number for any name.
    pub fn known(&mut self, name: &'a str) -> Sym {
        let (start, hash) = digest(name);
        self.intern(name, start, hash)
    }

    /// Whether two names look the same, even if they stand for different things.
    pub fn look_same(&self, a: Sym, b: Sym) -> bool {
        a == b || self.name(a) == self.name(b)
    }

    /// A name that no other is equal to, even if it looks the same.
    pub fn fresh(&mut self, name: &'a str) -> Sym {
        self.names.push(name);
        Sym(self.names.len() as u32 - 1)
    }

    fn grow(&mut self) {
        let mask = self.table.len() * 2 - 1;
        let mut table = vec![Slot::default(); mask + 1];
        for slot in self.table.iter().filter(|s| s.sym != 0) {
            let mut at = (digest(self.names[slot.sym as usize - 1]).1 >> 32) as usize & mask;
            while table[at].sym != 0 {
                at = (at + 1) & mask;
            }
            table[at] = *slot;
        }
        self.table = table;
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    pub fn name(&self, sym: Sym) -> &'a str {
        self.names[sym.0 as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_names_have_fixed_numbers() {
        let symbols = Symbols::new(0);
        for (i, (word, _)) in KEYWORDS.iter().enumerate() {
            assert_eq!(symbols.name(Sym(i as u32)), *word);
        }
        for &builtin in Builtin::ALL {
            assert_eq!(symbols.name(Sym::of(builtin)), builtin.name());
            assert_eq!(Sym::of(builtin).builtin(), Some(builtin));
        }
        assert_eq!(symbols.name(Sym::DUNDER_NAME), "__name__");
        assert_eq!(symbols.name(Sym::comparison(CompareOp::Ge)), "__ge__");
        assert_eq!(symbols.name(Sym::binary(BinaryOp::Pow, Side::Right)), "__rpow__");
        assert_eq!(symbols.name(Sym::binary(BinaryOp::Shr, Side::Both)), "__irshift__");
        assert_eq!(Sym::DUNDER_NAME.builtin(), None);
    }

    #[test]
    fn many_names_stay_apart() {
        let names: Vec<String> = (0..5000).map(|i| format!("a_rather_long_name_{i}")).collect();
        let mut symbols = Symbols::new(0);
        let mut add = |name| {
            let (start, hash) = digest(name);
            symbols.intern(name, start, hash)
        };
        let first: Vec<Sym> = names.iter().map(|n| add(n)).collect();
        let second: Vec<Sym> = names.iter().map(|n| add(n)).collect();
        assert_eq!(first, second);
        assert!(names.iter().zip(first).all(|(name, sym)| symbols.name(sym) == name));
    }
}
