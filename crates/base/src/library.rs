//! Python's library, as the build script has prepared it: all of its text, and what each part needs.

use crate::parts::{IS_NAME, Row, mixed};
use std::ops::Range;

// `FILES` has the module of each file, and where that starts and ends in `TEXT`. `OWN_PATHS` is the module for
// the paths of this system, which programs know as `os.path`, and `SAME` has all that are the same as another
// one. The files in `SET_ARGUMENTS` change the arguments of an exception.
include!(concat!(env!("OUT_DIR"), "/tables.rs"));

/// The texts of all files, each followed by [`crate::Source::PADDING`] zero bytes.
pub const TEXT: &str = include_str!(concat!(env!("OUT_DIR"), "/library.py"));

/// A definition in a file of the library, or an import. It is known by its number.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Part(u16);

/// What a part needs.
pub enum Need {
    Part(Part),
    /// Any method with this name, and what the first files have by it.
    Name(Name),
}

/// A name that something in the library has, known by its number.
#[derive(Clone, Copy)]
pub struct Name(u16);

impl Part {
    pub const COUNT: usize = ROWS.len();

    /// Those of a file: everything on its first level, and the methods that a program can do without.
    pub fn of_file(file: usize) -> [impl DoubleEndedIterator<Item = Part>; 2] {
        let (first, methods, end) = PARTS_OF_FILES[file - 1];
        [first..methods, methods..end].map(|range| range.map(Part))
    }

    /// The part with a number, if it is one of these.
    pub fn at(index: usize) -> Option<Part> {
        (index < Part::COUNT).then_some(Part(index as u16))
    }

    pub fn index(self) -> usize {
        self.0.into()
    }

    /// What the build script has found out about it.
    pub fn row(self) -> &'static Row {
        &ROWS[self.index()]
    }

    /// Where it is in [`TEXT`].
    pub fn place(self) -> Range<usize> {
        self.row().lo as usize..self.row().hi as usize
    }

    pub fn text(self) -> &'static str {
        &TEXT[self.place()]
    }

    /// All that can be meant.
    pub fn names(self) -> impl Iterator<Item = &'static str> {
        let (start, count) = self.row().names;
        NAMES_OF_PARTS[start.into()..][..count.into()].iter().map(|&name| Name(name).text())
    }

    pub fn needs(self) -> impl Iterator<Item = Need> {
        let (start, count) = self.row().needs;
        NEEDS[start as usize..][..count.into()].iter().map(|&need| match usize::from(need) >= IS_NAME {
            true => Need::Name(Name(need - IS_NAME as u16)),
            false => Need::Part(Part(need)),
        })
    }

    /// The class around a method that a program can do without, or before `date.min = ...`.
    pub fn class(self) -> Option<Part> {
        self.row().class.map(Part)
    }

    /// Those of its methods that a program can do without.
    pub fn methods(self) -> impl Iterator<Item = Part> {
        let (first, count) = self.row().methods;
        (first..first + count).map(Part)
    }

    /// The file that this is in.
    pub fn file(self) -> usize {
        self.row().file.into()
    }

    /// The file that this imports, and the name it has there.
    pub fn import(self) -> Option<(&'static str, usize)> {
        let module = self.row().module?;
        let mut words = self.text().split_ascii_whitespace().skip(1);
        Some((words.next()?, module.into()))
    }
}

impl Name {
    pub const COUNT: usize = NAMES.len();

    /// The number of a word, if it is the name of something in the library.
    pub fn of(word: &str) -> Option<Name> {
        let mut at = mixed(word) as usize;
        loop {
            // Zero is none, and all others are one more.
            let name = Name(SLOTS[at % SLOTS.len()].checked_sub(1)?);
            if name.text() == word {
                return Some(name);
            }
            at += 1;
        }
    }

    pub fn index(self) -> usize {
        self.0.into()
    }

    pub fn text(self) -> &'static str {
        let (at, len) = NAMES[self.index()];
        &TEXT[at as usize..][..len.into()]
    }

    /// All parts that this can mean.
    pub fn parts(self) -> impl Iterator<Item = Part> {
        let [from, to] = [0, 1].map(|next| LEADS_OF_NAMES[self.index() + next].into());
        LEADS[from..to].iter().map(|&part| Part(part))
    }
}
