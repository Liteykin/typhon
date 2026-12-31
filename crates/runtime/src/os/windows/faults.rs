//! Instructions that couldn't run. The system asks the handlers of the program about each of them.

use super::Handle;
use crate::os::{Fault, Handler};
use core::ffi::c_int;

const ACCESS: u32 = 0xC000_0005;
/// The other reasons that a program can have on purpose: an instruction that doesn't exist, a
/// division by zero, and one whose result is too large.
const OTHERS: [u32; 3] = [0xC000_001D, 0xC000_0094, 0xC000_0095];

/// The offsets of the frame pointer, the stack pointer, the address of the instruction and, on ARM,
/// the return address.
#[cfg(target_arch = "aarch64")]
const REGISTERS: [usize; 4] = [0xF0, 0x100, 0x108, 0xF8];
#[cfg(target_arch = "x86_64")]
const REGISTERS: [usize; 3] = [0xA0, 0x98, 0xF8];

/// What happened.
#[repr(C)]
struct Event {
    code: u32,
    flags: u32,
    next: *const Event,
    at: usize,
    count: u32,
    /// For a forbidden access, the second one is the address.
    details: [usize; 15],
}

/// What the system passes to a handler.
#[repr(C)]
struct State {
    event: *const Event,
    registers: *mut u8,
}

const GO_ON: c_int = -1;
const ASK_OTHERS: c_int = 0;

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn AddVectoredExceptionHandler(is_first: u32, handler: unsafe extern "system" fn(*const State) -> c_int) -> Handle;
    fn RemoveVectoredExceptionHandler(handler: Handle) -> u32;
}

/// As long as this exists, faults have a [`Handler`].
pub struct Catcher(Handle);

impl Catcher {
    pub fn new<H: Handler>() -> Catcher {
        // SAFETY: the handler stays until this is undone.
        Catcher(unsafe { AddVectoredExceptionHandler(1, handler::<H>) })
    }
}

impl Drop for Catcher {
    fn drop(&mut self) {
        // SAFETY: it was added in `new`.
        unsafe { RemoveVectoredExceptionHandler(self.0) };
    }
}

/// The system calls this when an instruction couldn't run.
///
/// # Safety
/// Only the system may call this.
unsafe extern "system" fn handler<H: Handler>(state: *const State) -> c_int {
    // SAFETY: the system passes valid pointers, and the offsets are where it keeps these values.
    unsafe {
        let State { event, registers } = *state;
        let is_access = (*event).code == ACCESS;
        if !is_access && !OTHERS.contains(&(*event).code) {
            return ASK_OTHERS;
        }
        let read = |index: usize| registers.add(REGISTERS[index]).cast::<usize>().read();
        let fault = Fault {
            at: read(2),
            frame: read(0),
            link: if REGISTERS.len() > 3 { read(3) } else { 0 },
            stack: read(1),
            address: is_access.then(|| (*event).details[1]),
        };
        let Some(next) = H::handle(&fault) else { return ASK_OTHERS };
        registers.add(REGISTERS[2]).cast::<usize>().write(next);
        GO_ON
    }
}
