//! The questions that the runtime asks compiled code.

use crate::Routine;

/// A question about an object that is inside of a list or another value. A function of the program
/// answers it: it takes one or two objects and returns one number. For `Equal`, the second object
/// can be `None`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[repr(u8)]
pub enum Hook {
    /// The text that `repr` gives.
    Show,
    Equal,
    Hash,
    /// Whether the first object is less than the second one.
    Before,
    /// The text that `str` gives, for an uncaught exception.
    Tell,
    /// The value of a member of an `IntEnum`.
    Number,
    /// The text of a member of a `StrEnum`, or the tuple of a `NamedTuple`.
    Plain,
    /// The same for a member that is a real number, which `repr` writes as a text.
    Real,
    /// What the object's `==` says to something that it has nothing to do with. The answer has a bit
    /// of [`kind`] for each kind of value that it can be equal to, and maybe [`kind::ASKED`] and
    /// [`kind::FINAL`].
    Others,
    /// Whether the object is equal to one of a class that has nothing to do with its own. The answer
    /// is one of [`foreign`].
    Foreign,
    /// Nobody needs the object any more. The answer means nothing.
    End,
    /// The same for an object whose class has a `__del__`.
    Del,
    /// The same for an object that weak references can lead to, after its `__del__`.
    Weak,
    /// The program ends, and hands over what the variables of its modules have. The object and the
    /// answer mean nothing.
    Last,
    /// A signal came while a file waited, and the program looks at it first. The object and the
    /// answer mean nothing.
    Signal,
}

/// Why a program that ends isn't done yet, if one of its objects still has something to do.
pub const HELD: &str = "a generator or coroutine that is still in a `with` or `try` when the program ends \
    is not supported yet";

impl Hook {
    pub const ALL: [Hook; 15] = [
        Hook::Show,
        Hook::Equal,
        Hook::Hash,
        Hook::Before,
        Hook::Tell,
        Hook::Number,
        Hook::Plain,
        Hook::Real,
        Hook::Others,
        Hook::Foreign,
        Hook::End,
        Hook::Del,
        Hook::Weak,
        Hook::Last,
        Hook::Signal,
    ];

    /// All that can decide whether an object is equal to something.
    pub const EQUALITY: [Hook; 6] = [Hook::Equal, Hook::Number, Hook::Plain, Hook::Real, Hook::Others, Hook::Foreign];

    /// The same with its hash, for the keys of a dictionary.
    pub const KEYS: [Hook; 7] =
        [Hook::Hash, Hook::Equal, Hook::Number, Hook::Plain, Hook::Real, Hook::Others, Hook::Foreign];

    /// The same with its order.
    const ORDER: [Hook; 7] =
        [Hook::Before, Hook::Equal, Hook::Number, Hook::Plain, Hook::Real, Hook::Others, Hook::Foreign];

    /// Whether the runtime asks this when an object goes away, and not because a routine wants to
    /// know something.
    pub fn is_end(self) -> bool {
        matches!(self, Hook::End | Hook::Del | Hook::Weak | Hook::Last)
    }
}

/// What a value is for an `__eq__` that has nothing to do with it.
pub mod kind {
    pub const BOOL: u8 = 1;
    pub const INT: u8 = 1 << 1;
    pub const FLOAT: u8 = 1 << 2;
    pub const TEXT: u8 = 1 << 3;
    /// A list, a tuple, or anything else without a class of the program.
    pub const GROUP: u8 = 1 << 4;
    pub const OBJECT: u8 = 1 << 5;
    pub const ALL: u8 = BOOL | INT | FLOAT | TEXT | GROUP | OBJECT;
    /// The `__eq__` gets `None` in place of any other kind, because it does the same with both.
    pub const ASKED: u8 = 1 << 6;
    /// It never returns `NotImplemented`, so nobody asks the other side after a no.
    pub const FINAL: u8 = 1 << 7;
}

/// What an `__eq__` says about an object of a class that it has a test for.
pub mod foreign {
    pub const NO: u8 = 0;
    pub const YES: u8 = 1;
    /// It returned `NotImplemented`, so the other object decides.
    pub const OPEN: u8 = 2;
    /// It has no test for the class.
    pub const UNKNOWN: u8 = 3;
}

impl Routine {
    /// What this routine can ask, mostly about the objects that it gets or those inside of them.
    pub fn hooks(self) -> &'static [Hook] {
        use Routine::*;
        match self {
            PrintObject | PrintLarge => &[Hook::Show],
            HashObject => &[Hook::Hash, Hook::Number, Hook::Plain, Hook::Real],
            Equal | ListHasObject => &Hook::EQUALITY,
            InOrder | ListSortBy => &Hook::ORDER,
            MapFindObject | MapPlaceObject | MapTakeObject | MapFindOther | MapTakeOther | MapTakeAny | MapTidy
            | MapReserve | MapCopy | MapMerge | SetCombine | SetReduce | SetCompare => &Hook::KEYS,
            JsonWrite => &[Hook::Number, Hook::Plain, Hook::Real],
            TextInput | FileRead | FileLine | FileReadBytes | FileLineBytes | FilePeek => &[Hook::Signal],
            _ => &[],
        }
    }

    pub fn asks(self) -> bool {
        !self.hooks().is_empty()
    }
}
