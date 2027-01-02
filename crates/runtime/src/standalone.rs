//! What only programs from `typhon build` need. `typhon run` doesn't use this.

use crate::convention::compiled;
use crate::errors::{self, Exception, Told};
use crate::hooks::Answerer;
use crate::memory::Mapping;
use crate::objects::Ref;
use crate::os::stacks::{restore_limits, save_limits, set_limits};
use crate::os::{Access, STACK_RESERVE, complain, has_variable, is_terminal, leave};
use crate::places::{Entries, Place, Text, on_the_stack};
use crate::traceback::{Raised, Trace, exit_code, show};
use crate::{Context, text as texts};
use alloc::{string::String, vec, vec::Vec};
use core::arch::naked_asm;
use typhon_abi::{Failure, HELD, Hook};

/// The size of the stack. Its lower end is an odd multiple of this size, so one bit is set in every
/// address on the stack, and a recursive function only has to test that bit.
pub const STACK: usize = 1 << STACK_BIT;
pub const STACK_BIT: u32 = 26;

/// The size of the memory below the stack that surely belongs to the program. A function can use
/// some after its test, and the traceback of an overflow is printed there too.
const BELOW: usize = 1 << 20;

/// The upper end of the stack, in memory of the size [`MEMORY`] from `start` on.
const fn top(start: usize) -> usize {
    (start + BELOW + STACK).next_multiple_of(2 * STACK)
}

const MEMORY: usize = BELOW + 3 * STACK;

/// A place where the program can stop.
#[repr(C)]
pub struct Site {
    entries: Entries,
    /// The message of an `assert`, or null.
    message: *const Text,
    /// A [`Failure`] plus one, or 0 if the routine that was just called has noted it.
    failure: u64,
}

/// The context of the program, which has only one thread.
#[unsafe(export_name = "typhon_context")]
static mut CONTEXT: Context = Context::new();

compiled! {
    /// Runs a program on a separate stack.
    ///
    /// # Safety
    /// `entry` must be the program's start, `layouts` must have `size` bytes, and this must be
    /// the only call.
    #[unsafe(export_name = "typhon_start")]
    pub unsafe extern fn start(entry: usize, layouts: *const u8, size: usize) {
        let context = &raw mut CONTEXT;
        // SAFETY: the caller promises this, and nothing else uses the context yet.
        unsafe {
            (*context).prepare(core::slice::from_raw_parts(layouts, size));
            run(entry);
        }
    }

    /// The same for a program without any objects. It doesn't need the code that prepares for them,
    /// which would be half of a small program.
    ///
    /// # Safety
    /// `entry` must be the program's start, and this must be the only call.
    #[unsafe(export_name = "typhon_start_without_objects")]
    pub unsafe extern fn start_without_objects(entry: usize) {
        let context = &raw mut CONTEXT;
        // SAFETY: the caller promises this, and nothing else uses the context yet.
        unsafe {
            (*context).prepare_output();
            run(entry);
        }
    }
}

/// Runs a program whose context is prepared.
///
/// # Safety
/// `entry` must be the program's start, and this must be the only call.
unsafe fn run(entry: usize) {
    // Windows counts memory as soon as something may be done with it, so only the stack gets that far.
    let is_counted = cfg!(windows);
    let memory = if is_counted { Mapping::reserved(MEMORY) } else { Mapping::new(MEMORY) };
    let start = memory.range().start;
    let top = top(start);
    let end = top - STACK - BELOW;
    if is_counted {
        memory.allow(end - start..top - start, Access::Change);
    }
    memory.keep();
    let context = &raw mut CONTEXT;
    // SAFETY: nothing else uses the context yet. The program can use the stack and also the memory
    // below it, so a function may use a little more after its test.
    unsafe {
        on_stack(top, entry, end);
        if (*context).ends.is_some() {
            on_stack(top, end_all as *const () as usize, end);
        }
        (*context).finish();
    }
    if cfg!(windows) {
        // Nothing of C runs around the program there, so it ends itself.
        leave(0);
    }
}

compiled! {
    /// The last thing that a program does, if its objects have to do something before they go away.
    extern fn end_all() {
        let context = &raw mut CONTEXT;
        // SAFETY: there is a single thread, and nothing else uses the context any more.
        unsafe { (*context).end_all(false) };
    }

    /// Notes the function that answers a hook for the objects of a shape.
    ///
    /// # Safety
    /// Only the program's start may call this, with a [`Hook`] and a function that fits.
    #[unsafe(export_name = "typhon_hook")]
    pub unsafe extern fn hook(shape: usize, hook: usize, function: usize) {
        let context = &raw mut CONTEXT;
        // SAFETY: there is a single thread, and nothing else uses the context right now.
        unsafe { (*context).add_hook(shape, Hook::ALL[hook], Answerer { address: function, find_wide: None }) };
    }

    /// Prints the traceback, and ends the program.
    ///
    /// # Safety
    /// `site` must be one of the program's constants.
    #[unsafe(export_name = "typhon_stop")]
    pub unsafe extern fn stop(site: &'static Site) -> ! {
        let known = (site.failure as usize).checked_sub(1).map(|index| Failure::ALL[index]);
        // SAFETY: the caller promises this, and all of these are constants too.
        unsafe { stop_at(known, site.entries, site.message) }
    }
}

/// The same for a routine that was called from the place with these entries.
///
/// # Safety
/// They must be constants of the program, like the entries of all calls on its stack.
unsafe fn stop_at(known: Option<Failure>, entries: Entries, message: *const Text) -> ! {
    let context = &raw mut CONTEXT;
    // SAFETY: there is a single thread, and nothing else uses the context any more.
    let cx = unsafe { &mut *context };
    cx.finish();
    let failure = known.or(cx.failure()).expect("the routine said what went wrong");
    let detail = cx.take_message().map(String::from);
    let mut all: Vec<Raised<*const Place>> = vec![];
    let told = cx.tell();
    let is_held = cx.held > 0 && failure.exception().is_some();
    if let Some(Told { status: Some(status), message, .. }) =
        told.last().filter(|_| matches!(failure, Failure::Raised | Failure::Passed) && !is_held)
    {
        cx.finish();
        complain(message);
        cx.end_all(true);
        cx.finish();
        leave(*status);
    }
    all.extend(told.into_iter().map(raised));
    cx.finish();
    if !matches!(failure, Failure::Raised | Failure::Passed) {
        let message = if message.is_null() { detail } else { Some(text(message)) };
        all.push(Raised::plain(Trace::new(), failure, message));
    }
    let last = all.last_mut().expect("something stopped the program");
    last.notes += &cx.last_line();
    // SAFETY: the caller promises this.
    unsafe {
        entries.each(&mut |entry| last.trace.add(entry));
        on_the_stack(&mut |entry| last.trace.add(entry));
    }
    let failure = if is_held { Failure::NotYet } else { failure };
    if is_held {
        all.push(Raised::plain(Trace::new(), failure, Some(HELD.into())));
    }
    let color = is_terminal(2) && !has_variable(c"NO_COLOR");
    complain(&show(&all, place, color));
    // There is no room for more after an endless recursion.
    if failure.exception().is_some() && failure != Failure::Recursion {
        cx.end_all(false);
        cx.finish();
    }
    leave(exit_code(failure))
}

/// An exception whose places are constants of the program.
fn raised(told: Told) -> Raised<*const Place> {
    let mut trace = Trace::new();
    // SAFETY: a program notes these constants as its places.
    told.places.into_iter().for_each(|place| unsafe {
        let ((place, wanted), mut number) = (errors::parts_of(place), 0);
        Entries::at(place).each(&mut |entry| {
            number += 1;
            if wanted == 0 || wanted == number {
                trace.add(entry);
            }
        });
    });
    let Told { kind, message, notes, is_cause, .. } = told;
    let inner = told.inner.into_iter().map(|told| told.into_iter().map(raised).collect()).collect();
    Raised { trace, kind, message, notes, is_cause, status: None, inner }
}

/// What a traceback shows for a place.
fn place(place: *const Place) -> String {
    // SAFETY: such pointers only come from the program's constants.
    unsafe { (*place).get() }
}

/// The text in one of the program's constants.
fn text(text: *const Text) -> String {
    // SAFETY: such pointers only come from the program's constants.
    unsafe { (*text).get() }.into_owned()
}

compiled! {
    /// The traceback of an exception that the program has caught.
    #[unsafe(export_name = "typhon_ErrorTrace")]
    pub extern fn error_trace(cx: &mut Context, error: Exception) -> Ref {
        let all: Vec<Raised<*const Place>> = errors::about(cx, error, false).into_iter().map(raised).collect();
        texts::new(cx, &[&show(&all, place, false)])
    }
}

/// Declares routines that also need to know where they are called from.
macro_rules! with_place {
    ($($export:literal $name:ident($($param:ident: $ty:ty),*);)*) => {$(compiled! {
        /// # Safety
        /// `place` must be a constant of the program.
        #[unsafe(export_name = $export)]
        pub unsafe extern fn $name(cx: &mut Context $(, $param: $ty)*, place: Entries) {
            if let Err(failure) = errors::$name(cx $(, $param)*, place.address()) {
                // SAFETY: the caller promises this.
                unsafe { stop_at(Some(failure), place, core::ptr::null()) }
            }
        }
    })*};
}

with_place! {
    "typhon_Fail" fail(failure: usize, message: texts::Text);
    "typhon_Throw" throw(error: Exception);
    "typhon_Note" note();
    "typhon_Forget" forget();
}

/// Calls `entry` with another stack, from `top` down to `end`. Its first frame has no caller.
#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn on_stack(top: usize, entry: usize, end: usize) {
    naked_asm!(
        "stp x29, x30, [sp, #-32]!",
        "str x19, [sp, #16]",
        save_limits!(),
        "mov x19, sp",
        "mov sp, x0",
        set_limits!("x0", "x2"),
        "mov x29, #0",
        "blr x1",
        "mov sp, x19",
        restore_limits!(),
        "ldr x19, [sp, #16]",
        "ldp x29, x30, [sp], #32",
        "ret",
    )
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "sysv64" fn on_stack(top: usize, entry: usize, end: usize) {
    naked_asm!(
        "push rbp",
        "push rbx",
        save_limits!(),
        "mov rbx, rsp",
        "mov rsp, rdi",
        set_limits!("rdi", "rdx"),
        "xor ebp, ebp",
        "call rsi",
        "mov rsp, rbx",
        restore_limits!(),
        "pop rbx",
        "pop rbp",
        "ret",
    )
}

const _: () = assert!(STACK > 64 * STACK_RESERVE);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_always_room_below_the_stack() {
        for start in (0..4 * STACK).step_by(4 << 10) {
            let top = top(start);
            assert!(top - STACK >= start + BELOW && top <= start + MEMORY, "memory from {start:#x} on");
            assert!((top - STACK) & STACK != 0 && (top - 1) & STACK != 0 && (top - STACK - 1) & STACK == 0);
        }
    }
}

/// What Rust needs from a program that doesn't use its standard library.
#[cfg(standalone)]
mod rust {
    use crate::os::{complain, leave};
    use core::alloc::{GlobalAlloc, Layout};
    use core::cell::UnsafeCell;
    use core::ffi::c_void;

    #[cfg_attr(windows, link(name = "ucrtbase", kind = "raw-dylib"))]
    unsafe extern "C" {
        fn malloc(size: usize) -> *mut c_void;
        fn calloc(count: usize, size: usize) -> *mut c_void;
        fn realloc(memory: *mut c_void, size: usize) -> *mut c_void;
        fn free(memory: *mut c_void);
    }

    /// Numbers are written into small pieces of memory that are soon needed again. So freed pieces
    /// stay here, in a list for each size in steps of 16 bytes, and each of them has the address of
    /// the next one.
    struct System(UnsafeCell<[*mut u8; SIZES]>);

    const SIZES: usize = 17;

    // SAFETY: a built program has only one thread.
    unsafe impl Sync for System {}

    /// The index of the list with pieces of this size, if there is one.
    const fn list_for(size: usize) -> Option<usize> {
        let list = size.div_ceil(16);
        if list < SIZES { Some(list) } else { None }
    }

    // SAFETY: C's functions do what this asks for. Their memory is aligned to 16 bytes, and nothing
    // here needs more. Only this type uses the lists, and no two calls overlap.
    unsafe impl GlobalAlloc for System {
        #[inline(never)]
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            // SAFETY: a piece in a list has the address of the next one, or 0. Any size is fine for
            // `malloc`, and it is rounded up to that of the list where it will go.
            unsafe {
                let Some(list) = list_for(layout.size()) else { return malloc(layout.size()).cast() };
                let first = &mut (*self.0.get())[list];
                let piece = *first;
                if piece.is_null() {
                    return malloc(list * 16).cast();
                }
                *first = piece.cast::<*mut u8>().read();
                piece
            }
        }

        #[inline(never)]
        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            // SAFETY: large pieces come straight from `calloc`, so the OS hands back zero pages on
            // demand; small cached pieces are zeroed in place.
            unsafe {
                if list_for(layout.size()).is_none() {
                    return calloc(1, layout.size()).cast();
                }
                let memory = self.alloc(layout);
                if !memory.is_null() {
                    memory.write_bytes(0, layout.size());
                }
                memory
            }
        }

        #[inline(never)]
        unsafe fn dealloc(&self, memory: *mut u8, layout: Layout) {
            // SAFETY: it comes from `alloc` with the same size, so there is room for an address.
            unsafe {
                let Some(list) = list_for(layout.size()) else { return free(memory.cast()) };
                let first = &mut (*self.0.get())[list];
                memory.cast::<*mut u8>().write(*first);
                *first = memory;
            }
        }

        unsafe fn realloc(&self, memory: *mut u8, layout: Layout, size: usize) -> *mut u8 {
            // SAFETY: the memory comes from `alloc` with the old size. A small piece moves unless the
            // new size belongs to the same list.
            unsafe {
                match (list_for(layout.size()), list_for(size)) {
                    (None, None) => realloc(memory.cast(), size).cast(),
                    (old, new) if old == new => memory,
                    _ => {
                        let new = self.alloc(Layout::from_size_align_unchecked(size, layout.align()));
                        if !new.is_null() {
                            new.copy_from_nonoverlapping(memory, layout.size().min(size));
                            self.dealloc(memory, layout);
                        }
                        new
                    }
                }
            }
        }
    }

    #[global_allocator]
    static SYSTEM: System = System(UnsafeCell::new([core::ptr::null_mut(); SIZES]));

    #[inline]
    fn give_up() -> ! {
        complain("Typhon has a bug: its runtime failed. The program itself isn't to blame.\n");
        leave(70)
    }

    #[panic_handler]
    fn panic(_: &core::panic::PanicInfo) -> ! {
        give_up()
    }

    /// Rust's compiled libraries refer to this function, but nothing here ever unwinds. Windows
    /// also asks it about faults that nobody expects.
    #[cfg_attr(windows, unsafe(export_name = "__CxxFrameHandler3"))]
    #[cfg_attr(unix, unsafe(export_name = "rust_eh_personality"))]
    extern "C" fn personality() -> ! {
        give_up()
    }
}

/// What LLVM expects from every program on Windows. It calls these functions on its own.
#[cfg(all(standalone, windows))]
mod expected {
    use core::ffi::{c_int, c_void};

    #[expect(dead_code, reason = "only the linker needs these")]
    #[link(name = "ucrtbase", kind = "raw-dylib")]
    unsafe extern "C" {
        fn memcmp(a: *const c_void, b: *const c_void, size: usize) -> c_int;
        fn memcpy(to: *mut c_void, from: *const c_void, size: usize) -> *mut c_void;
        fn memmove(to: *mut c_void, from: *const c_void, size: usize) -> *mut c_void;
        fn memset(to: *mut c_void, byte: c_int, size: usize) -> *mut c_void;
        fn strlen(text: *const i8) -> usize;
        fn wcslen(text: *const u16) -> usize;
        fn ceil(x: f64) -> f64;
    }

    #[link(name = "ntdll", kind = "raw-dylib")]
    unsafe extern "C" {
        /// Touches every page of a large frame.
        fn __chkstk();
    }

    /// Says that the program uses floats.
    #[unsafe(no_mangle)]
    static _fltused: c_int = 0;
}
