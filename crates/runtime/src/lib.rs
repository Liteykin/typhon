//! The runtime of compiled programs: a stack, output, objects, and everything that is too long to
//! repeat in compiled code.
//!
//! Compiled code keeps the address of its [`Context`] in one register. It finds everything else
//! from there, so the code itself contains no addresses to fill in.
//!
//! Only the modules that are marked for it below may contain unsafe code. Each of them hides one
//! kind of it. The other modules have to follow two rules that the compiler can't check: an object
//! is only used as long as it has an owner, and a search in a dictionary or a set uses the kind of
//! keys that it has. Debug builds look for violations of both.
//!
//! Finished programs contain this crate, and Rust's standard library would be ten times as large as
//! the rest of them. So it only uses the system's C library.

#![no_std]
#![deny(unsafe_code)]

extern crate alloc;
#[cfg(test)]
extern crate std;

mod addresses;
mod barriers;
mod bytes;
mod bzip;
mod calls;
#[allow(unsafe_code)]
mod checksums;
#[allow(unsafe_code)]
mod clib;
mod codecs;
mod contents;
#[allow(unsafe_code)]
mod context;
mod convention;
mod copies;
mod deflated;
mod digits;
#[cfg(unix)]
mod direct;
mod ends;
#[allow(unsafe_code)]
mod errors;
#[cfg(unix)]
mod events;
#[allow(unsafe_code)]
mod exports;
#[allow(unsafe_code)]
mod files;
mod floats;
mod format;
mod hashes;
#[allow(unsafe_code)]
mod heap;
#[allow(unsafe_code)]
mod hooks;
mod json;
mod keys;
#[cfg(unix)]
mod languages;
#[allow(unsafe_code)]
mod large;
mod limbs;
#[allow(unsafe_code)]
mod lists;
#[allow(unsafe_code)]
mod lzma;
#[allow(unsafe_code)]
mod machine;
#[allow(unsafe_code)]
mod maps;
#[allow(unsafe_code)]
mod marks;
mod math;
#[allow(unsafe_code)]
mod memory;
mod memos;
mod numbers;
#[allow(unsafe_code)]
mod objects;
mod options;
#[allow(unsafe_code)]
mod os;
mod packed;
mod patterns;
mod pickling;
#[allow(unsafe_code)]
mod places;
#[allow(unsafe_code)]
mod plain;
mod pretty;
mod printable;
mod processes;
mod processor;
mod quoted;
#[cfg(unix)]
mod records;
#[allow(unsafe_code)]
mod room;
mod rotations;
#[cfg(unix)]
mod shared;
mod shortened;
mod signals;
mod slots;
#[cfg(unix)]
mod sockets;
#[allow(unsafe_code)]
mod sorting;
#[allow(unsafe_code)]
mod standalone;
mod system;
#[allow(unsafe_code)]
mod text;
mod texts;
mod traceback;
mod unicode;
mod unpickling;
#[allow(unsafe_code)]
mod values;
mod views;
#[allow(unsafe_code)]
mod word;
#[allow(unsafe_code)]
mod zstd;

pub use context::{
    CONTEXT_SEED, Context, ENTER, EXTRA, FAILED, GLOBALS, HAND_OVER, LARGE, LAST_TEXT, POINT, TAKEN, WANTS_SEARCH,
    WHOLES,
};
pub use context::{free_pieces, routine};
pub use errors::{Told, parts_of};
pub use heap::{LARGEST as LARGEST_PIECE, STEP as PIECE};
pub use machine::{Machine, Stop, Versions, Wide};
pub use maps::{MAP_FACTOR, MAP_GONE, MAP_IS_SORTED, MAP_MARKS, MAP_SIZE, MAP_TABLE};
pub use memory::Code;
pub use objects::{Link, Objects, Shape};
#[cfg(unix)]
pub use os::processes::geteuid;
pub use os::{FAULTS_NEED_STACK, STACK_RESERVE, complain};
pub use standalone::STACK_BIT;
pub use traceback::{Raised, Trace, exit_code, show};
