//! Calls to Windows, and to its C library.
//!
//! The functions are declared here, with the libraries that have them. So a program needs nothing
//! but Windows to be linked and to run. Everything goes the way that CPython goes on Windows,
//! because that decides which error a program gets: the numbers of open files, and what is done with
//! them, are those of the C library. What is done with a path mostly comes from the system itself.

use super::{Access, MOST_AT_ONCE, signals, write_all};
use alloc::{format, string::String, vec, vec::Vec};
use core::cell::Cell;
use core::ffi::{CStr, c_char, c_int, c_void};
use core::marker::PhantomData;
use core::mem::MaybeUninit;
use core::ptr::{NonNull, null, null_mut};
use core::sync::atomic::{AtomicI32, AtomicU32, Ordering::Relaxed};

pub mod console;
pub mod errors;
pub mod events;
pub mod faults;
pub mod files;
pub mod frames;
pub mod numbered;
pub mod processes;
pub mod stacks;
pub mod times;
pub mod triggers;

pub use console::size_of_terminal;
pub use errors::*;
pub use files::*;
pub use times::*;

/// The name of the system in Python.
pub const NAME: &str = "win32";

/// What ends a line of a text file.
pub const LINE_END: &str = "\r\n";

/// How much free stack a function must have before it calls a routine. The system also puts what it
/// says about a fault there, and calls the handler.
pub const STACK_RESERVE: usize = 128 << 10;

/// How the texts of objects show where they are.
pub fn shown_address(address: usize) -> String {
    format!("0x{address:016X}")
}

/// Whether that much also has to be free to notice that the stack is full.
pub const FAULTS_NEED_STACK: bool = true;

pub const APPEND: c_int = 0x8;
pub const CREATE: c_int = 0x100;
pub const TRUNCATE: c_int = 0x200;
pub const ONLY_NEW: c_int = 0x400;
pub const CLOSE_ON_EXEC: c_int = 0x80;
pub const WRITE_ONLY: c_int = 1;
pub const READ_AND_WRITE: c_int = 2;
/// Without this, the C library changes the ends of lines.
const BINARY: c_int = 0x8000;

pub const FROM_START: c_int = 0;
pub const FROM_HERE: c_int = 1;
pub const FROM_END: c_int = 2;

/// An open file, a clock, or anything else of the system.
type Handle = *mut c_void;

const NO_HANDLE: Handle = usize::MAX as Handle;

// What each program says to the system about itself: it can work with paths of more than 260 letters.
// This is a resource of the type 24 with the number 1 in American English. Each of these has a table
// with one entry, and the last one leads to the text.
core::arch::global_asm!(
    ".section .rsrc$01, \"dr\"",
    ".long 0, 0, 0, 0x10000, 24, 0x80000018",
    ".long 0, 0, 0, 0x10000, 1, 0x80000030",
    ".long 0, 0, 0, 0x10000, 1033, 0x48",
    ".rva typhon_manifest",
    ".long 2f - typhon_manifest, 0, 0",
    ".section .rsrc$02, \"dr\"",
    "typhon_manifest:",
    ".ascii \"<assembly xmlns='urn:schemas-microsoft-com:asm.v1' manifestVersion='1.0'>\"",
    ".ascii \"<application xmlns='urn:schemas-microsoft-com:asm.v3'><windowsSettings>\"",
    ".ascii \"<longPathAware xmlns='http://schemas.microsoft.com/SMI/2016/WindowsSettings'>true</longPathAware>\"",
    ".ascii \"</windowsSettings></application></assembly>\"",
    "2:",
);

/// A text in UTF-16 that ends with a zero, as the system expects it.
pub struct Path(Vec<u16>);

impl From<&CStr> for Path {
    fn from(path: &CStr) -> Path {
        path.to_string_lossy().as_ref().into()
    }
}

impl From<&str> for Path {
    fn from(path: &str) -> Path {
        Path(path.encode_utf16().chain([0]).collect())
    }
}

/// Where a [`Path`] starts. A function that reads it up to the zero can be called with any of these.
#[derive(Clone, Copy)]
#[repr(transparent)]
struct Start<'a>(NonNull<u16>, PhantomData<&'a Path>);

impl Path {
    fn start(&self) -> Start<'_> {
        Start(NonNull::from(&self.0[0]), PhantomData)
    }
}

/// The text in a buffer, which ends with a zero.
fn until_zero(text: &[u16]) -> String {
    String::from_utf16_lossy(text.split(|&unit| unit == 0).next().unwrap_or_default())
}

/// Calls a function of the system that writes a text into a buffer, and returns its size. That is
/// the size that it needs if the buffer is too small, and 0 after a failure.
fn text_from(mut write: impl FnMut(*mut u16, u32) -> u32) -> Option<String> {
    let mut text = vec![0u16; 1024];
    loop {
        let size = write(text.as_mut_ptr(), text.len() as u32) as usize;
        if size == 0 {
            failed();
            return None;
        }
        if size < text.len() {
            return Some(String::from_utf16_lossy(&text[..size]));
        }
        text.resize(size + 1, 0);
    }
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn VirtualAlloc(at: *mut u8, size: usize, how: u32, access: u32) -> *mut u8;
    fn VirtualProtect(at: *mut u8, size: usize, access: u32, old: &mut u32) -> c_int;
    fn VirtualFree(at: *mut u8, size: usize, how: u32) -> c_int;
    fn FlushInstructionCache(process: Handle, start: *const u8, size: usize) -> c_int;
    safe fn GetCurrentProcess() -> Handle;
    safe fn GetFileType(file: Handle) -> u32;
    safe fn GetLastError() -> u32;
    safe fn SetLastError(number: u32);
    safe fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    safe fn GetCurrentProcessId() -> u32;
    safe fn GetActiveProcessorCount(group: u16) -> u32;
    fn GetEnvironmentVariableW(name: Start, to: *mut u16, size: u32) -> u32;
    safe fn GetEnvironmentStringsW() -> *mut u16;
    fn FreeEnvironmentStringsW(all: *mut u16) -> c_int;
}

#[link(name = "bcryptprimitives", kind = "raw-dylib")]
unsafe extern "system" {
    fn ProcessPrng(to: *mut u8, size: usize) -> c_int;
}

#[link(name = "ucrtbase", kind = "raw-dylib")]
unsafe extern "C" {
    safe fn _configure_wide_argv(how: c_int) -> c_int;
    safe fn __p___argc() -> &'static c_int;
    safe fn __p___wargv() -> &'static *const *const u16;
    safe fn _exit(code: c_int) -> !;
}

/// The size of a text in UTF-16.
///
/// # Safety
/// The text must end with a zero.
unsafe fn size_of_text(text: *const u16) -> usize {
    // SAFETY: the caller promises this.
    (0..).take_while(|&index| unsafe { *text.add(index) } != 0).count()
}

/// # Safety
/// The text must end with a zero.
unsafe fn text_at(text: *const u16) -> String {
    // SAFETY: the caller promises this.
    String::from_utf16_lossy(unsafe { core::slice::from_raw_parts(text, size_of_text(text)) })
}

/// The name and the arguments that the program was started with.
pub fn arguments() -> Vec<Vec<u8>> {
    const AS_THEY_ARE: c_int = 1;
    _configure_wide_argv(AS_THEY_ARE);
    let all = *__p___wargv();
    // SAFETY: the C library has this many texts, and none of them changes.
    (0..*__p___argc() as usize).map(|index| unsafe { text_at(*all.add(index)) }.into_bytes()).collect()
}

/// All variables of the environment, as `name=value`.
pub fn variables() -> Vec<Vec<u8>> {
    let start = GetEnvironmentStringsW();
    let (mut all, mut at) = (vec![], start);
    // SAFETY: there is one text after the other, and an empty one at the end.
    unsafe {
        while *at != 0 {
            let size = size_of_text(at);
            // The system also keeps the folders of the drives here, without a name.
            if *at != u16::from(b'=') {
                all.push(text_at(at).into_bytes());
            }
            at = at.add(size + 1);
        }
        FreeEnvironmentStringsW(start);
    }
    all
}

/// Whether the environment has this variable.
pub fn has_variable(name: &CStr) -> bool {
    // SAFETY: this only asks for the size.
    unsafe { GetEnvironmentVariableW(Path::from(name).start(), null_mut(), 0) != 0 }
}

/// The id of this process.
pub fn process() -> i64 {
    GetCurrentProcessId().into()
}

/// The number of processors.
pub fn processors() -> i64 {
    const ALL_GROUPS: u16 = 0xFFFF;
    GetActiveProcessorCount(ALL_GROUPS).into()
}

/// A random number from the system.
#[cold]
pub fn random() -> u64 {
    let mut number = [0; 8];
    // SAFETY: the pointer and the size describe `number`. This never fails.
    unsafe { ProcessPrng(number.as_mut_ptr(), number.len()) };
    u64::from_ne_bytes(number)
}

/// Ends the program.
pub fn leave(code: i32) -> ! {
    // The C library has nothing left to do, because nothing is written with its own buffers.
    _exit(code)
}

const RESERVE: u32 = 0x2000;
const COMMIT: u32 = 0x1000;
const RELEASE: u32 = 0x8000;

fn number_for(access: Access) -> u32 {
    match access {
        Access::Nothing => 0x1,
        Access::Change => 0x4,
        Access::Run => 0x20,
    }
}

/// New memory full of zeros. It only takes up space where it is touched. This is a null pointer if
/// there is none left.
pub fn new_memory(size: usize, access: Access) -> *mut u8 {
    let how = if matches!(access, Access::Nothing) { RESERVE } else { RESERVE | COMMIT };
    // SAFETY: new memory doesn't touch any other memory.
    unsafe { VirtualAlloc(null_mut(), size, how, number_for(access)) }
}

/// Changes what the program may do with whole pages of such memory. Returns whether that worked.
///
/// # Safety
/// Nothing may use the memory in another way after this.
pub unsafe fn allow(start: *mut u8, size: usize, access: Access) -> bool {
    // SAFETY: the caller promises this. Pages that were only reserved are there after the first
    // call, and it leaves the others as they are.
    unsafe {
        !VirtualAlloc(start, size, COMMIT, number_for(access)).is_null()
            && VirtualProtect(start, size, number_for(access), &mut 0) != 0
    }
}

/// # Safety
/// It must be all of what [`new_memory`] returned, and nothing may use it any more.
pub unsafe fn free_memory(start: *mut u8, _: usize) {
    // SAFETY: the caller promises this. The system knows the size.
    unsafe { VirtualFree(start, 0, RELEASE) };
}

/// Makes sure that the processor sees newly written code.
pub fn publish_code(start: *const u8, size: usize) {
    // SAFETY: the range is memory that was just written.
    unsafe { FlushInstructionCache(GetCurrentProcess(), start, size) };
}
