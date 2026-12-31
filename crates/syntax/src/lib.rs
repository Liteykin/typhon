//! From text to a syntax tree.
//!
//! The tree is a few flat lists instead of a web of pointers. Everything refers to
//! everything else by a 4-byte number, in the order of the source, so later stages read
//! memory from front to back.

#![forbid(unsafe_code)]

mod about;
mod bases;
mod evaluated;
mod examples;
mod frames;
mod generic;
mod left_out;
mod lexer;
pub mod listed;
mod lives;
mod packed;
mod parser;
mod split;
mod symbols;
mod texts;
mod timed;
mod token;
mod tree;
mod variables;
mod wrap;
mod written;

pub use about::{Detail, Fact};
pub use bases::Above;
pub use evaluated::{EvaluatedText, evaluated};
pub use examples::{Examples, examples};
pub use frames::{Shown, entry, shown};
pub use generic::{Generic, Item, StandsFor, TypeParam};
pub use left_out::LeftOut;
pub use lives::Lives;
pub use packed::{PackedFormats, packed};
pub use parser::{instead, methods_of_bytes, methods_of_class, parse, parse_partly};
pub use split::{Act, Written};
pub use symbols::{Builtin, LATER, Side, Sym, Symbols};
pub use timed::{STATEMENT, TimedTexts, timed};
pub use token::{Kind, Token};
pub use tree::*;
pub use wrap::Left;
pub use written::{Do, Say};

/// The words of a file, for tools that change its text. There are none if one of them is wrong.
pub fn words(source: &typhon_base::Source, file: usize) -> Option<Vec<Token>> {
    let mut symbols = Symbols::new(0);
    let mut lexer = lexer::Lexer::new(source, file);
    let mut words = vec![];
    loop {
        let word = lexer.next(&mut symbols);
        match word.kind {
            Kind::End => return lexer.problem.is_none().then_some(words),
            Kind::Error => return None,
            _ => words.push(word),
        }
    }
}
