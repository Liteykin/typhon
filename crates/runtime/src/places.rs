//! Finds out where a program is, from its stack and its exception tables.
//!
//! For every call, those tables say which code handles an exception that comes out of it. Compiled
//! programs have no such code. Instead, each call has the address of the text for its place there.
//! LLVM keeps these tables right when it inlines functions: such a call then has the texts of all
//! functions around it, from the innermost to the outermost. The tables aren't touched during
//! normal execution.

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use alloc::{string::String, vec, vec::Vec};
use core::arch::naked_asm;
use core::ffi::{c_int, c_void};
use core::slice;
use typhon_abi::marks::Marks;

/// A text in the program's constants: its size, and then its bytes.
#[repr(C)]
pub struct Text {
    size: usize,
    bytes: [u8; 0],
}

impl Text {
    /// # Safety
    /// This must be one of the program's constants.
    pub unsafe fn get(&self) -> Cow<'_, str> {
        // SAFETY: the bytes come right after the size.
        String::from_utf8_lossy(unsafe { slice::from_raw_parts((&raw const self.bytes).cast(), self.size) })
    }
}

/// A place in the source, as a traceback shows it: how many lines that takes, and then these.
#[repr(C)]
pub struct Place {
    size: usize,
    lines: [Line; 0],
}

/// A line with its end, and the marks under it.
#[repr(C)]
struct Line {
    text: *const Text,
    marks: Marks,
}

impl Place {
    /// # Safety
    /// This must be one of the program's constants.
    pub unsafe fn get(&self) -> String {
        let mut out = String::new();
        // SAFETY: the lines come right after their number, and their texts are constants too.
        unsafe {
            for line in slice::from_raw_parts((&raw const self.lines).cast::<Line>(), self.size) {
                out += &(*line.text).get();
                if line.marks != Marks::NONE {
                    out += "    ";
                    line.marks.write(&mut out);
                    out += "\n";
                }
            }
        }
        out
    }
}

/// Entries of a traceback, from the innermost to the outermost, with a null pointer at the end.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Entries(*const *const Place);

impl Entries {
    /// The address as a number, for a list of places.
    pub fn address(self) -> usize {
        self.0 as usize
    }

    pub fn at(address: usize) -> Entries {
        Entries(address as *const *const Place)
    }

    /// # Safety
    /// This must be one of the program's constants.
    pub unsafe fn each(self, each: &mut impl FnMut(*const Place)) {
        let mut next = self.0;
        // SAFETY: a null pointer ends the list.
        unsafe {
            while !(*next).is_null() {
                each(*next);
                next = next.add(1);
            }
        }
    }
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

/// The start of every function's frame: the address of its caller's frame, and its return address.
#[repr(C)]
struct Frame {
    above: *const Frame,
    back: usize,
}

/// Calls `each` with the entries of all calls on the stack, from the innermost to the outermost.
///
/// # Safety
/// Only the program's own functions may be on the stack, up to a frame without a caller.
#[inline(always)]
pub unsafe fn on_the_stack(each: &mut impl FnMut(*const Place)) {
    let mut frame: *const Frame;
    // SAFETY: this only reads a register.
    unsafe {
        #[cfg(target_arch = "aarch64")]
        core::arch::asm!("mov {}, x29", out(reg) frame);
        #[cfg(target_arch = "x86_64")]
        core::arch::asm!("mov {}, rbp", out(reg) frame);
    }
    // After an endless recursion, the same few calls are on the stack a million times.
    let mut known: BTreeMap<usize, Vec<Entries>> = BTreeMap::new();
    // SAFETY: every function keeps these two words in its frame.
    unsafe {
        while !frame.is_null() {
            let Frame { above, back } = frame.read();
            let entries = known.entry(back).or_insert_with(|| handlers_at(above, back));
            entries.iter().for_each(|entries| entries.each(each));
            frame = above;
        }
    }
}

/// Gets the entries of a call from the system's tables.
///
/// # Safety
/// The function that contains `back` must have its frame at `frame`.
unsafe fn handlers_at(frame: *const Frame, back: usize) -> Vec<Entries> {
    struct Wanted {
        back: usize,
        found: Vec<Entries>,
    }
    extern "C" fn look(at: *mut c_void, wanted: *mut c_void) -> c_int {
        // SAFETY: the unwinder passes on a valid frame and the data that it got.
        unsafe {
            let wanted = &mut *wanted.cast::<Wanted>();
            if _Unwind_GetIP(at) != wanted.back {
                return 0;
            }
            let table = _Unwind_GetLanguageSpecificData(at);
            if !table.is_null() {
                // The call is right before its return address.
                wanted.found = handlers(table, wanted.back - 1 - _Unwind_GetRegionStart(at));
            }
        }
        STOP
    }
    const STOP: c_int = 5;
    let mut wanted = Wanted { back, found: vec![] };
    // SAFETY: the caller promises that the frame fits.
    unsafe { backtrace_from(look, (&raw mut wanted).cast(), frame, back) };
    wanted.found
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

/// The entries for the call at an offset, from a function's table.
///
/// # Safety
/// `table` must be a function's table, in the format that C++ uses as well.
unsafe fn handlers(table: *const u8, offset: usize) -> Vec<Entries> {
    let mut found = vec![];
    let mut at = Reader(table);
    // SAFETY: this follows the format of the table.
    unsafe {
        let landing = at.byte();
        if landing != OMITTED {
            at.value(landing);
        }
        let encoding = at.byte();
        if encoding == OMITTED {
            return found;
        }
        let types = at.unsigned();
        let types = at.0.add(types);
        let calls = at.byte();
        let size = at.unsigned();
        let actions = at.0.add(size);
        while at.0 < actions {
            let (start, size, _) = (at.value(calls), at.value(calls), at.value(calls));
            let action = at.unsigned();
            if !(start..start + size).contains(&offset) || action == 0 {
                continue;
            }
            let mut action = Reader(actions.add(action - 1));
            loop {
                let number = action.signed();
                if number > 0 {
                    let step = if matches!(encoding & 0xF, 0x3 | 0xB) { 4 } else { 8 };
                    let place = types.offset(-number * step);
                    found.push(Entries(Reader(place).pointer(encoding)));
                }
                let from = action.0;
                match action.signed() {
                    0 => return found,
                    next => action = Reader(from.offset(next)),
                }
            }
        }
    }
    found
}

/// Reads the numbers of an exception table.
struct Reader(*const u8);

const OMITTED: u8 = 0xFF;

impl Reader {
    unsafe fn byte(&mut self) -> u8 {
        // SAFETY: the caller stays inside of the table.
        unsafe {
            let byte = self.0.read();
            self.0 = self.0.add(1);
            byte
        }
    }

    /// A number with seven bits in each byte, the lowest first.
    unsafe fn bits(&mut self) -> (u64, u32, u8) {
        let (mut value, mut shift) = (0, 0);
        loop {
            // SAFETY: the caller stays inside of the table.
            let byte = unsafe { self.byte() };
            value |= u64::from(byte & 0x7F) << shift;
            shift += 7;
            if byte < 0x80 {
                return (value, shift, byte);
            }
        }
    }

    unsafe fn unsigned(&mut self) -> usize {
        // SAFETY: the caller stays inside of the table.
        unsafe { self.bits().0 as usize }
    }

    unsafe fn signed(&mut self) -> isize {
        // SAFETY: the caller stays inside of the table.
        let (value, shift, last) = unsafe { self.bits() };
        let sign = if last & 0x40 != 0 && shift < 64 { u64::MAX << shift } else { 0 };
        (value | sign) as isize
    }

    /// A number in one of the encodings that the table can choose.
    unsafe fn value(&mut self, encoding: u8) -> usize {
        // SAFETY: the caller stays inside of the table.
        unsafe {
            let (value, size) = match encoding & 0xF {
                0x1 => return self.unsigned(),
                0x3 => (self.0.cast::<u32>().read_unaligned() as usize, 4),
                0xB => (self.0.cast::<i32>().read_unaligned() as usize, 4),
                _ => (self.0.cast::<usize>().read_unaligned(), 8),
            };
            self.0 = self.0.add(size);
            value
        }
    }

    /// A pointer, which can be relative to its own place, or lead to the real one.
    unsafe fn pointer<T>(&mut self, encoding: u8) -> *const T {
        let from = if encoding & 0x70 == 0x10 { self.0 as usize } else { 0 };
        // SAFETY: the caller stays inside of the table.
        unsafe {
            let address = self.value(encoding).wrapping_add(from);
            if encoding & 0x80 != 0 { *(address as *const *const T) } else { address as *const T }
        }
    }
}
