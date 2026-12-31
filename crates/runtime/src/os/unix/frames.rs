//! The calls on a stack. Every function keeps the address of its caller's frame and its return
//! address at the start of its own frame.

use core::arch::naked_asm;
use core::ffi::{c_int, c_void};

/// The start of a frame.
#[repr(C)]
#[derive(Clone, Copy)]
struct Frame {
    above: *const Frame,
    back: usize,
}

/// The frame of the caller, and where the call returns to.
///
/// # Safety
/// `frame` must be the frame of a function that hasn't returned.
pub unsafe fn caller(frame: usize) -> (usize, usize) {
    // SAFETY: the caller promises this.
    let Frame { above, back } = unsafe { (frame as *const Frame).read() };
    (above as usize, back)
}

/// All calls on the stack of a finished program, from the innermost to the outermost.
pub struct Calls(*const Frame);

impl Calls {
    /// Starts at the function that uses this.
    ///
    /// # Safety
    /// Only the program's own functions may be on the stack, up to a frame without a caller.
    #[inline(always)]
    pub unsafe fn here() -> Calls {
        let mut frame: *const Frame;
        // SAFETY: this only reads a register.
        unsafe {
            #[cfg(target_arch = "aarch64")]
            core::arch::asm!("mov {}, x29", out(reg) frame);
            #[cfg(target_arch = "x86_64")]
            core::arch::asm!("mov {}, rbp", out(reg) frame);
        }
        Calls(frame)
    }
}

impl Iterator for Calls {
    type Item = Call;

    fn next(&mut self) -> Option<Call> {
        // SAFETY: whoever made this promised that all frames are there.
        let Frame { above, back } = unsafe { self.0.as_ref() }?;
        let call = Call { frame: self.0, back: *back };
        self.0 = *above;
        Some(call)
    }
}

/// A call that hasn't returned.
pub struct Call {
    frame: *const Frame,
    /// Where it returns to.
    pub back: usize,
}

/// Gets a frame, and the data of the search.
type Look = extern "C" fn(*mut c_void, *mut c_void) -> c_int;

// These functions are a part of every C compiler's runtime.
unsafe extern "C" {
    fn _Unwind_Backtrace(each: Look, data: *mut c_void) -> c_int;
    fn _Unwind_GetIP(frame: *mut c_void) -> usize;
    fn _Unwind_GetRegionStart(frame: *mut c_void) -> usize;
    fn _Unwind_GetLanguageSpecificData(frame: *mut c_void) -> *const u8;
}

impl Call {
    /// The exception table of the function that made the call, and where the call is in that
    /// function.
    pub fn table(&self) -> Option<(*const u8, usize)> {
        struct Wanted {
            back: usize,
            found: Option<(*const u8, usize)>,
        }
        extern "C" fn look(at: *mut c_void, wanted: *mut c_void) -> c_int {
            // SAFETY: the unwinder passes on a valid frame and the data that it got.
            unsafe {
                let wanted = &mut *wanted.cast::<Wanted>();
                if _Unwind_GetIP(at) != wanted.back {
                    return 0;
                }
                let table = _Unwind_GetLanguageSpecificData(at);
                // The call is right before its return address.
                let offset = wanted.back - 1 - _Unwind_GetRegionStart(at);
                wanted.found = (!table.is_null()).then_some((table, offset));
            }
            STOP
        }
        const STOP: c_int = 5;
        let mut wanted = Wanted { back: self.back, found: None };
        // SAFETY: the frame belongs to the function that was called.
        unsafe { backtrace_from(look, (&raw mut wanted).cast(), self.frame, self.back) };
        wanted.found
    }
}

/// `_Unwind_Backtrace`, as if it was called from another place on the stack: the unwinder finds a
/// frame that says so.
#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn backtrace_from(each: Look, data: *mut c_void, frame: *const Frame, back: usize) {
    naked_asm!(
        ".cfi_startproc",
        "stp x29, x30, [sp, #-32]!",
        "stp x2, x3, [sp, #16]",
        "add x29, sp, #16",
        ".cfi_def_cfa w29, 16",
        ".cfi_offset w30, -8",
        ".cfi_offset w29, -16",
        "bl {backtrace}",
        "ldp x29, x30, [sp], #32",
        "ret",
        ".cfi_endproc",
        backtrace = sym _Unwind_Backtrace,
    )
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C" fn backtrace_from(each: Look, data: *mut c_void, frame: *const Frame, back: usize) {
    naked_asm!(
        ".cfi_startproc",
        "push rbp",
        "push rcx",
        "push rdx",
        "mov rbp, rsp",
        ".cfi_def_cfa rbp, 16",
        ".cfi_offset rip, -8",
        ".cfi_offset rbp, -16",
        "call {backtrace}",
        "add rsp, 16",
        "pop rbp",
        "ret",
        ".cfi_endproc",
        backtrace = sym _Unwind_Backtrace,
    )
}
