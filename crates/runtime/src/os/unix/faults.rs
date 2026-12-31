//! Instructions that couldn't run. The system sends a signal for each of them.

use crate::memory::Mapping;
use crate::os::{Fault, Handler};
use core::ffi::{c_int, c_void};
use core::ptr::null_mut;

const SIGILL: c_int = 4;
const SIGTRAP: c_int = 5;
const SIGFPE: c_int = 8;
const SIGSEGV: c_int = 11;
const SIGNALS: [c_int; 5] = [SIGILL, SIGTRAP, SIGFPE, SIGSEGV, system::SIGBUS];

/// The handler can't use the program's stack, which may be full.
const STACK: usize = 64 << 10;

#[cfg(target_os = "macos")]
mod system {
    use super::*;

    pub const SIGBUS: c_int = 10;
    pub const ON_STACK: c_int = 0x1;
    pub const WITH_DETAILS: c_int = 0x40;
    /// The offset of the address of the fault in the details of a signal.
    pub const ADDRESS: usize = 24;

    // The offsets of the frame pointer, the stack pointer, the address of the instruction and, on
    // ARM, the return address.
    #[cfg(target_arch = "aarch64")]
    pub const REGISTERS: [usize; 4] = [248, 264, 272, 256];
    #[cfg(target_arch = "x86_64")]
    pub const REGISTERS: [usize; 3] = [64, 72, 144];

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Action {
        pub handler: usize,
        pub mask: u32,
        pub flags: c_int,
    }

    pub const USUAL: Action = Action { handler: 0, mask: 0, flags: 0 };

    #[repr(C)]
    pub struct SignalStack {
        pub base: *mut c_void,
        pub size: usize,
        pub flags: c_int,
    }

    /// The registers of an interrupted program, as the system saved them.
    ///
    /// # Safety
    /// `state` must be the third argument of a signal handler.
    pub unsafe fn registers(state: *mut u8) -> *mut u8 {
        // SAFETY: the state has a pointer to the registers.
        unsafe { state.add(48).cast::<*mut u8>().read() }
    }
}

#[cfg(target_os = "linux")]
mod system {
    use super::*;

    pub const SIGBUS: c_int = 7;
    pub const ON_STACK: c_int = 0x0800_0000;
    pub const WITH_DETAILS: c_int = 0x4;
    pub const ADDRESS: usize = 16;

    #[cfg(target_arch = "aarch64")]
    pub const REGISTERS: [usize; 4] = [416, 432, 440, 424];
    #[cfg(target_arch = "x86_64")]
    pub const REGISTERS: [usize; 3] = [120, 160, 168];

    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Action {
        pub handler: usize,
        pub mask: [u64; 16],
        pub flags: c_int,
        pub restorer: usize,
    }

    pub const USUAL: Action = Action { handler: 0, mask: [0; 16], flags: 0, restorer: 0 };

    #[repr(C)]
    pub struct SignalStack {
        pub base: *mut c_void,
        pub flags: c_int,
        pub size: usize,
    }

    /// The registers of an interrupted program, as the system saved them.
    ///
    /// # Safety
    /// `state` must be the third argument of a signal handler.
    pub unsafe fn registers(state: *mut u8) -> *mut u8 {
        state
    }
}

use system::{Action, REGISTERS, SignalStack, USUAL};

// These types say more than those of the standard library, which the tests also contain.
#[allow(suspicious_runtime_symbol_definitions)]
unsafe extern "C" {
    fn sigaction(signal: c_int, new: *const Action, old: *mut Action) -> c_int;
    fn sigaltstack(new: *const SignalStack, old: *mut SignalStack) -> c_int;
}

/// As long as this exists, faults have a [`Handler`].
pub struct Catcher {
    old: [Action; SIGNALS.len()],
    old_stack: SignalStack,
    _stack: Mapping,
}

impl Catcher {
    pub fn new<H: Handler>() -> Catcher {
        let stack = Mapping::new(STACK);
        let new_stack = SignalStack { base: stack.start().cast(), size: STACK, flags: 0 };
        let mut old_stack = SignalStack { base: null_mut(), size: 0, flags: 0 };
        let mut old = [USUAL; SIGNALS.len()];
        let handler = handler::<H> as extern "C" fn(c_int, *const u8, *mut u8) as usize;
        let action = Action { handler, flags: system::ON_STACK | system::WITH_DETAILS, ..USUAL };
        // SAFETY: the handler and its stack stay until all of this is undone.
        unsafe {
            sigaltstack(&new_stack, &mut old_stack);
            SIGNALS.iter().zip(&mut old).for_each(|(&signal, old)| _ = sigaction(signal, &action, old));
        }
        Catcher { old, old_stack, _stack: stack }
    }
}

impl Drop for Catcher {
    fn drop(&mut self) {
        // SAFETY: all of these were there before.
        unsafe {
            SIGNALS.iter().zip(&self.old).for_each(|(&signal, old)| _ = sigaction(signal, old, null_mut()));
            sigaltstack(&self.old_stack, null_mut());
        }
    }
}

/// The system calls this when an instruction couldn't run.
extern "C" fn handler<H: Handler>(signal: c_int, details: *const u8, state: *mut u8) {
    // SAFETY: the system passes valid pointers, and the offsets are where it keeps these values.
    unsafe {
        let registers = system::registers(state);
        let read = |index: usize| registers.add(REGISTERS[index]).cast::<usize>().read();
        let is_access = matches!(signal, SIGSEGV | system::SIGBUS);
        let fault = Fault {
            at: read(2),
            frame: read(0),
            link: if REGISTERS.len() > 3 { read(3) } else { 0 },
            stack: read(1),
            address: is_access.then(|| details.add(system::ADDRESS).cast::<usize>().read()),
        };
        match H::handle(&fault) {
            Some(next) => registers.add(REGISTERS[2]).cast::<usize>().write(next),
            None => _ = sigaction(signal, &USUAL, null_mut()),
        }
    }
}
