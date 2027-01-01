//! What every stage of the compiler shares: places in the source, messages, sets and graphs.

#![forbid(unsafe_code)]

pub mod diff;
mod graph;
mod hash;
mod json;
mod kept;
pub mod library;
mod names;
pub mod parts;
mod quick;
mod report;
mod set;
mod source;

pub use graph::Graph;
pub use hash::Hasher;
pub use json::Json;
pub use kept::{Early, Kept, Part};
pub use names::{closest, is_standard};
pub use quick::{QuickMap, QuickSet};
pub use report::{Diagnostic, Help, Label, listed};
pub use set::Set;
pub use source::{Evaluated, Example, File, Packed, PackedProblem, Piece, Source, Span, Text, Timed};

pub mod render;
