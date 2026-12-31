//! The calls on a stack.
//!
//! The system has a table that says for most functions how to get from their frame to that of their
//! caller. The others are compiled code and a few functions in assembly. They keep the address of
//! the caller's frame and the return address at the start of their own frame.

use core::ffi::c_void;
use core::ptr::null;

/// The registers of a function, as the system writes them.
#[repr(C, align(16))]
struct Registers([u64; WORDS]);

// The number of registers and other values in 8 bytes each, and where some of them are.
#[cfg(target_arch = "aarch64")]
const WORDS: usize = 912 / 8;
#[cfg(target_arch = "aarch64")]
const FRAME: usize = 0xF0 / 8;
#[cfg(target_arch = "aarch64")]
const STACK: usize = 0x100 / 8;
#[cfg(target_arch = "aarch64")]
const AT: usize = 0x108 / 8;
/// How far before a return address the system looks for the call. With zero it takes the address as
/// it is, because compilers never let such a call be the last instruction.
#[cfg(target_arch = "aarch64")]
const CALL: usize = 4;
#[cfg(target_arch = "x86_64")]
const CALL: usize = 0;
#[cfg(target_arch = "x86_64")]
const WORDS: usize = 1232 / 8;
#[cfg(target_arch = "x86_64")]
const FRAME: usize = 0xA0 / 8;
#[cfg(target_arch = "x86_64")]
const STACK: usize = 0x98 / 8;
#[cfg(target_arch = "x86_64")]
const AT: usize = 0xF8 / 8;

/// What the system knows about a function. The first number is where it starts in its program.
#[repr(C)]
struct Function([u32; 3]);

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn RtlLookupFunctionEntry(at: usize, program: &mut usize, history: *const c_void) -> *const Function;
    fn RtlVirtualUnwind(
        kind: u32,
        program: usize,
        at: usize,
        function: *const Function,
        registers: *mut Registers,
        data: &mut *const u8,
        frame: &mut usize,
        saved: *const c_void,
    ) -> *const c_void;
    fn RtlCaptureContext(registers: *mut Registers);
}

impl Registers {
    /// Goes from a function in the system's table to its caller. Returns its exception table and
    /// where the call is in the function, if it is one of the program's own. `None` stands for a
    /// function that isn't in the table of the system.
    ///
    /// # Safety
    /// The registers must be those of a function that hasn't returned.
    unsafe fn leave(&mut self) -> Option<Option<(*const u8, usize)>> {
        const WITH_HANDLER: u32 = 1;
        let back = self.0[AT] as usize;
        let at = back - CALL;
        let mut program = 0;
        // SAFETY: the caller promises this, and the last arguments are for things that nobody needs.
        unsafe {
            let function = RtlLookupFunctionEntry(at, &mut program, null());
            let start = program + function.as_ref()?.0[0] as usize;
            let (mut data, mut frame) = (null(), 0);
            let handler = RtlVirtualUnwind(WITH_HANDLER, program, at, function, self, &mut data, &mut frame, null());
            // The call is right before its return address.
            Some((handler == typhon_personality as *const c_void).then(|| (data, back - 1 - start)))
        }
    }

    /// Goes from a function that isn't in the table to its caller. Returns `false` if there is none.
    ///
    /// # Safety
    /// The registers must be those of a function that hasn't returned.
    unsafe fn leave_simple(&mut self) -> bool {
        let frame = self.0[FRAME];
        if frame == 0 {
            return false;
        }
        // SAFETY: the caller promises that the function has such a frame.
        let [above, back] = unsafe { (frame as *const [u64; 2]).read() };
        (self.0[FRAME], self.0[AT], self.0[STACK]) = (above, back, frame + 16);
        true
    }
}

/// The program's own functions name this as what handles their exceptions, which never happens. It
/// marks their exception tables.
#[unsafe(no_mangle)]
unsafe extern "C" fn typhon_personality() -> u32 {
    const ASK_OTHERS: u32 = 1;
    ASK_OTHERS
}

/// The frame of the next compiled function outside of one, and where the call returns to there.
///
/// # Safety
/// `frame` must be the frame of a compiled function that hasn't returned.
pub unsafe fn caller(frame: usize) -> (usize, usize) {
    let mut registers = Registers([0; WORDS]);
    registers.0[FRAME] = frame as u64;
    // SAFETY: the caller promises this. The functions of the runtime are all in the table.
    unsafe {
        registers.leave_simple();
        while registers.leave().is_some() {}
    }
    (registers.0[FRAME] as usize, registers.0[AT] as usize)
}

/// All calls on the stack of a finished program, from the innermost to the outermost.
pub struct Calls(Registers);

impl Calls {
    /// Starts at the function that uses this.
    ///
    /// # Safety
    /// Only the program's own functions may be on the stack, up to a frame without a caller.
    #[inline(always)]
    pub unsafe fn here() -> Calls {
        let mut registers = Registers([0; WORDS]);
        // SAFETY: there is enough room for all registers.
        unsafe { RtlCaptureContext(&mut registers) };
        Calls(registers)
    }
}

impl Iterator for Calls {
    type Item = Call;

    fn next(&mut self) -> Option<Call> {
        let back = self.0.0[AT] as usize;
        // SAFETY: whoever made this promised that all frames are there.
        unsafe {
            match self.0.leave() {
                Some(table) => Some(Call { back, table }),
                None => self.0.leave_simple().then_some(Call { back, table: None }),
            }
        }
    }
}

/// A call that hasn't returned.
pub struct Call {
    /// Where it returns to.
    pub back: usize,
    table: Option<(*const u8, usize)>,
}

impl Call {
    /// The exception table of the function that made the call, and where the call is in that
    /// function.
    pub fn table(&self) -> Option<(*const u8, usize)> {
        self.table
    }
}
