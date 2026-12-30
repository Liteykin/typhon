//! Turns the IR into machine code in memory.
//!
//! Functions don't depend on each other: each is lowered, proven, translated and compiled on its
//! own, on as many threads as the program is worth. Then the pieces are placed next to each other,
//! and the links between them are filled in.
//!
//! The code contains no addresses, so it can be saved and used again as it is. When a program has
//! changed, only the functions that are different are compiled.

mod compile;
mod image;
mod link;
// Running a program means trusting the machine code that was compiled from it.
#[allow(unsafe_code)]
mod trace;
mod translate;

pub use compile::{Options, compile, for_each};
pub use image::Program;
pub use trace::{Halt, Reason, Step};
