//! What the runtime needs from the operating system. Each kind has its own file with the same
//! functions, so that nothing outside of here has to know where it runs.

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::*;
