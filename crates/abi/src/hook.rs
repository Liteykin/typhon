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
    /// Whether the object's `==` has a say in what it is equal to that isn't an object. The answer is
    /// whether it can be equal to any such value.
    Others,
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
    pub const ALL: [Hook; 14] = [
        Hook::Show,
        Hook::Equal,
        Hook::Hash,
        Hook::Before,
        Hook::Tell,
        Hook::Number,
        Hook::Plain,
        Hook::Real,
        Hook::Others,
        Hook::End,
        Hook::Del,
        Hook::Weak,
        Hook::Last,
        Hook::Signal,
    ];

    /// Whether the runtime asks this when an object goes away, and not because a routine wants to
    /// know something.
    pub fn is_end(self) -> bool {
        matches!(self, Hook::End | Hook::Del | Hook::Weak | Hook::Last)
    }
}

impl Routine {
    /// What this routine can ask, mostly about the objects that it gets or those inside of them.
    pub fn hooks(self) -> &'static [Hook] {
        use Routine::*;
        match self {
            PrintObject | PrintLarge => &[Hook::Show],
            HashObject => &[Hook::Hash, Hook::Number, Hook::Plain, Hook::Real],
            Equal | ListHasObject => &[Hook::Equal, Hook::Number, Hook::Plain, Hook::Real, Hook::Others],
            InOrder | ListSortBy => &[Hook::Equal, Hook::Before, Hook::Number, Hook::Plain, Hook::Real, Hook::Others],
            MapFindObject | MapPlaceObject | MapTakeObject | MapFindOther | MapTakeOther | MapTakeAny | MapTidy
            | MapReserve | MapCopy | MapMerge | SetCombine | SetReduce | SetCompare => {
                &[Hook::Hash, Hook::Equal, Hook::Number, Hook::Plain, Hook::Real, Hook::Others]
            }
            JsonWrite => &[Hook::Number, Hook::Plain, Hook::Real],
            TextInput | FileRead | FileLine | FileReadBytes | FileLineBytes | FilePeek => &[Hook::Signal],
            _ => &[],
        }
    }

    pub fn asks(self) -> bool {
        !self.hooks().is_empty()
    }
}
