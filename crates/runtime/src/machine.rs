//! Runs compiled code on a stack of its own, and returns from wherever it stops.
//!
//! Compiled code doesn't handle errors where they occur. When a check fails, it runs into an
//! instruction that the processor refuses, and the system calls the signal handler of this module.
//! Running out of stack works the same way: the memory below the stack must not be touched. So a
//! program that doesn't fail pays nothing for these cases.

use crate::errors::{self, Exception, Told};
use crate::hooks::Answerer;
use crate::memory::{Code, Mapping, PAGE};
use crate::objects::Ref;
use crate::os::*;
use crate::text::{self, Text};
use crate::{Context, GLOBALS};
use alloc::{string::String, vec, vec::Vec};
use core::arch::naked_asm;
use core::ffi::c_int;
use core::ops::Range;
use core::ptr::null_mut;
use core::sync::atomic::{AtomicPtr, Ordering};
use typhon_abi::{Failure, Hook, Shape, layout};

const STACK: usize = 64 << 20;
/// The size of the memory below the stack that must not be touched. No single function skips it.
const GUARD: usize = 1 << 20;
/// How much free stack a function must have before it calls a routine.
pub const STACK_RESERVE: usize = 32 << 10;
const SIGNAL_STACK: usize = 64 << 10;
/// The stack for the methods of exceptions that run after the program has stopped.
const LAST_STACK: usize = 1 << 20;

const SIGNALS: [c_int; 5] = [SIGILL, SIGTRAP, SIGFPE, SIGSEGV, SIGBUS];

/// The memory for a program: guard, stack, context and module variables, in this order.
pub struct Machine {
    memory: Mapping,
    /// The number of module variables.
    globals: usize,
    /// The only object of each shape that has no parts, see [`WHOLES`](crate::WHOLES).
    wholes: Vec<u64>,
}

/// Where a program had to stop.
#[derive(Clone, Debug)]
pub struct Stop {
    /// The address of the instruction.
    pub at: usize,
    /// The registers that lead to the callers.
    pub frame: usize,
    pub link: usize,
    pub stack: usize,
    /// The program used up its stack.
    pub overflow: bool,
    /// What went wrong, if a routine noticed it.
    pub failure: Option<Failure>,
    /// The message for that, if it isn't always the same.
    pub message: Option<String>,
    /// The exceptions that led to this, the oldest first. With [`Failure::Raised`], the last one
    /// stopped the program. Their places are return addresses.
    pub told: Vec<Told>,
    /// Whether something would still have to run when its objects go away.
    pub is_held: bool,
    /// What the traceback says below everything else.
    pub last_line: String,
}

/// The program that is running, for the handler.
struct Running<'r> {
    /// The addresses of its code. The second part is only set when it is needed.
    code: [Range<usize>; 2],
    guard: Range<usize>,
    context: *mut Context,
    stop: Option<Stop>,
    told: Vec<Told>,
    versions: &'r mut dyn Versions,
}

/// What the program knows about its functions. All addresses are return addresses of calls.
pub trait Versions {
    /// The wide version of the function that made the call.
    fn wide(&mut self, back: usize) -> Wide;
    /// Where to return to instead if the result needs more than 64 bits. `None` if the caller tests
    /// for that itself.
    fn handler(&mut self, back: usize) -> Option<usize>;
    /// The traceback of these exceptions, the oldest first.
    fn show(&mut self, told: Vec<Told>) -> String;
}

/// The wide version of a function.
pub struct Wide {
    pub address: usize,
    /// The code that contains it.
    pub code: Range<usize>,
}

static RUNNING: AtomicPtr<Running<'static>> = AtomicPtr::new(null_mut());

impl Machine {
    /// The memory for a program with this many module variables, and these objects.
    pub fn new(globals: usize, layouts: &[u8]) -> Machine {
        let memory = Mapping::new(GUARD + STACK + GLOBALS + 8 * globals);
        memory.protect(GUARD, PROT_NONE);
        let mut machine = Machine { memory, globals, wholes: vec![] };
        machine.context().prepare(layouts);
        let shapes = machine.context().objects.as_ref().map_or(0, |objects| objects.shapes().len());
        machine.wholes = (0..shapes as u16).map(|shape| layout::whole(Shape(shape))).collect();
        machine.context().wholes = machine.wholes.as_ptr().expose_provenance();
        machine.context().fill_in_routines();
        machine.context().enter = enter_wide as unsafe extern "C" fn(&mut Context) -> usize as usize;
        machine.context().hand_over = hand_over as unsafe extern "C" fn(&mut Context, i64) -> i64 as usize;
        machine
    }

    /// Sets the program's `sys.argv`.
    pub fn set_arguments(&mut self, arguments: Vec<String>) {
        self.context().set_arguments(arguments);
    }

    /// Registers the compiled function that answers a question about objects of a shape. `looks`
    /// says whether it works with ints in objects that can be large.
    ///
    /// # Safety
    /// The function must be compiled for this runtime, and take the arguments of the question.
    pub unsafe fn add_hook(&mut self, shape: u16, hook: Hook, address: usize, looks: bool) {
        let find_wide = looks.then_some(find_wide as extern "C" fn(&mut Context, usize) -> usize);
        self.context().add_hook(shape as usize, hook, Answerer { address, find_wide });
    }

    pub(crate) fn context(&mut self) -> &mut Context {
        // SAFETY: the memory is zeroed, large enough and aligned to a page. Every field of a
        // context may be zero.
        unsafe { &mut *self.memory.start().add(GUARD + STACK).cast::<Context>() }
    }

    /// The current values of the module variables.
    fn variables(&self) -> Vec<usize> {
        let first = self.memory.start().wrapping_add(GUARD + STACK + GLOBALS).cast::<usize>();
        // SAFETY: they come after the context, where the memory is large enough for all of them.
        unsafe { core::slice::from_raw_parts(first, self.globals) }.to_vec()
    }

    /// Runs the code at `entry` to its end, or to the point where it has to stop.
    ///
    /// # Safety
    /// `entry` must be the start of a function in `code` that was compiled for this runtime, and
    /// that uses at most as many module variables as this machine has. The same goes for everything
    /// that `versions` returns.
    pub unsafe fn run(&mut self, code: &Code, entry: usize, versions: &mut dyn Versions) -> Result<(), Stop> {
        // SAFETY: the caller promises what this needs.
        unsafe { self.enter(code, entry, versions) }?;
        if cfg!(debug_assertions) && self.context().ends.is_none() {
            let variables = self.variables();
            assert_eq!(self.context().leaks(&variables), 0, "the program left memory behind");
        }
        Ok(())
    }

    /// Lets the objects that are left do what they have to do, once the program has ended. `exits`
    /// says whether it did that by itself.
    ///
    /// # Safety
    /// This must come after [`Machine::run`], with the same code.
    pub unsafe fn end_all(&mut self, code: &Code, exits: bool, versions: &mut dyn Versions) -> Result<(), Stop> {
        if self.context().ends.is_none() {
            return Ok(());
        }
        let entry = if exits { end_all::<true> } else { end_all::<false> } as extern "C" fn(&mut Context);
        // SAFETY: the caller promises that the code belongs to this machine, and `end_all` only
        // needs the context.
        unsafe { self.enter(code, entry as usize, versions) }
    }

    /// # Safety
    /// See [`Machine::run`].
    unsafe fn enter(&mut self, code: &Code, entry: usize, versions: &mut dyn Versions) -> Result<(), Stop> {
        let start = self.memory.range().start;
        let context: *mut Context = self.context();
        let mut running = Running {
            code: [code.range(), 0..0],
            guard: start..start + GUARD,
            context,
            stop: None,
            told: vec![],
            versions,
        };
        let signal_stack = Mapping::new(SIGNAL_STACK);
        let mut old_stack = SignalStack::new(null_mut(), 0);
        let mut old = [Action::new(0); SIGNALS.len()];
        let other = RUNNING.swap((&raw mut running).cast(), Ordering::AcqRel);
        assert!(other.is_null(), "one program runs at a time");
        // SAFETY: the handler only acts on code that `running` describes, which lives until the old
        // handlers are back. The caller promises what `enter` needs.
        let stop = unsafe {
            sigaltstack(&SignalStack::new(signal_stack.start(), SIGNAL_STACK), &mut old_stack);
            let action = Action::new(handler as extern "C" fn(c_int, *const u8, *mut u8) as usize);
            SIGNALS.iter().zip(&mut old).for_each(|(&signal, old)| {
                sigaction(signal, &action, old);
            });
            enter(context, entry, context as usize);
            let stop = (&raw mut running.stop).replace(None).map(|stop| ask(&raw mut running, stop));
            SIGNALS.iter().zip(&old).for_each(|(&signal, old)| {
                sigaction(signal, old, null_mut());
            });
            sigaltstack(&old_stack, null_mut());
            stop
        };
        RUNNING.store(null_mut(), Ordering::Release);
        self.context().finish();
        stop.map_or(Ok(()), Err)
    }

    /// Reads a word of the stopped program's stack.
    pub fn read(&self, address: usize) -> Option<usize> {
        let start = self.memory.range().start + GUARD;
        let inside = (start..start + STACK).contains(&address) && address.is_multiple_of(8);
        // SAFETY: the address is inside of the stack, and nothing is running on it.
        inside.then(|| unsafe { (address as *const usize).read() })
    }
}

/// Asks the program about the exceptions that made it stop.
///
/// # Safety
/// `running` must be the program that just stopped, and the handler must still be installed.
unsafe fn ask(running: *mut Running, stop: Stop) -> Stop {
    // SAFETY: only this function and the handler use `running`, and not at the same time.
    unsafe {
        let context = (*running).context;
        (*context).finish();
        let message = (*context).take_message().map(String::from);
        let stop = Stop { is_held: (*context).held > 0, last_line: (*context).last_line(), ..stop };
        if (*context).errors.is_none() {
            return Stop { message, ..stop };
        }
        // The stack still shows how the program got to where it stopped, so this uses another one.
        let last = Mapping::new(GUARD + LAST_STACK);
        last.protect(GUARD, PROT_NONE);
        (*running).guard = last.range().start..last.range().start + GUARD;
        enter(context, tell as extern "C" fn(&mut Context) as usize, last.range().end);
        let told = (&raw mut (*running).told).replace(vec![]);
        match (&raw mut (*running).stop).replace(None) {
            // A method of an exception failed in a way that can't be caught.
            Some(Stop { failure, overflow, .. }) => {
                let failure = if overflow { Some(Failure::Recursion) } else { failure };
                Stop { failure, message: None, told, ..stop }
            }
            None => Stop { message, told, ..stop },
        }
    }
}

extern "C" fn end_all<const EXITS: bool>(cx: &mut Context) {
    cx.end_all(EXITS);
}

extern "C" fn tell(cx: &mut Context) {
    let told = cx.tell();
    // SAFETY: `ask` waits for this.
    unsafe { (*RUNNING.load(Ordering::Acquire)).told = told };
}

/// Declares routines that also need the address that they are called from. Each passes that address
/// and the frame of the caller as further arguments, in the given registers.
macro_rules! with_place {
    ($($name:ident($($param:ident: $ty:ty),*) $back:literal $frame:literal, $x86_back:literal $x86_frame:literal;)*) => {$(
        /// # Safety
        /// Only compiled code may call this, and only with its own context.
        #[unsafe(naked)]
        pub unsafe extern "C" fn $name(_: &mut Context $(, _: $ty)*) {
            extern "C" fn then(cx: &mut Context $(, $param: $ty)*, back: usize, frame: usize) {
                if let Err(failure) = errors::$name(cx $(, $param)*, back) {
                    stop(cx, failure, back, frame);
                }
            }
            #[cfg(target_arch = "aarch64")]
            naked_asm!(concat!("mov ", $back, ", x30"), concat!("mov ", $frame, ", x29"), "b {then}", then = sym then);
            #[cfg(target_arch = "x86_64")]
            naked_asm!(
                concat!("mov ", $x86_back, ", [rsp]"),
                concat!("mov ", $x86_frame, ", rbp"),
                "jmp {then}",
                then = sym then
            );
        }
    )*};
}

with_place! {
    fail(failure: usize, message: Text) "x3" "x4", "rcx" "r8";
    throw(error: Exception) "x2" "x3", "rdx" "rcx";
    note() "x1" "x2", "rsi" "rdx";
    forget() "x1" "x2", "rsi" "rdx";
}

/// Stops the program at a call, for a reason that can't be caught.
fn stop(cx: &mut Context, failure: Failure, back: usize, frame: usize) -> ! {
    let running = RUNNING.load(Ordering::Acquire);
    let (link, stack, overflow, message, told) = (0, 0, false, None, vec![]);
    // The call is right before its return address.
    let (failure, last_line) = (Some(failure), String::new());
    let stop = Stop { at: back - 1, frame, link, stack, overflow, failure, message, told, is_held: false, last_line };
    // SAFETY: only compiled code gets here, so `running` lives. Nothing on the program's stack is
    // needed any more.
    unsafe {
        (&raw mut (*running).stop).write(Some(stop));
        leave_with(cx)
    }
}

/// Finds the wide version of the function that calls this, and returns its address.
///
/// # Safety
/// Only compiled code may call this, and only with its own context.
#[unsafe(naked)]
unsafe extern "C" fn enter_wide(context: &mut Context) -> usize {
    // The return address identifies the calling function.
    #[cfg(target_arch = "aarch64")]
    naked_asm!("mov x1, x30", "b {find}", find = sym find_wide);
    #[cfg(target_arch = "x86_64")]
    naked_asm!("mov rsi, [rsp]", "jmp {find}", find = sym find_wide);
}

extern "C" fn find_wide(_: &mut Context, back: usize) -> usize {
    let running = RUNNING.load(Ordering::Acquire);
    // SAFETY: compiled code only runs while `running` lives, and the handler isn't called before
    // this is done.
    unsafe {
        let wide = (*running).versions.wide(back);
        (*running).code[1] = wide.code;
        wide.address
    }
}

/// The traceback of an exception that the program has caught.
pub extern "C" fn error_trace(cx: &mut Context, error: Exception) -> Ref {
    let told = errors::about(cx, error, false);
    // SAFETY: compiled code only runs while `running` lives.
    let shown = unsafe { (*RUNNING.load(Ordering::Acquire)).versions.show(told) };
    text::new(cx, &[&shown])
}

/// Passes on the result of the function that calls this, right before it returns. If the result
/// needs more than 64 bits, or objects have such numbers, that function returns to another place.
///
/// So the code after a call never has to test its result. It only runs for numbers that fit.
///
/// # Safety
/// Only compiled code with a frame may call this, and only with its own context.
#[unsafe(naked)]
unsafe extern "C" fn hand_over(context: &mut Context, result: i64) -> i64 {
    // The return address is in the frame, next to the address of the caller's frame.
    #[cfg(target_arch = "aarch64")]
    naked_asm!("add x2, x29, #8", "b {redirect}", redirect = sym redirect);
    #[cfg(target_arch = "x86_64")]
    naked_asm!("lea rdx, [rbp + 8]", "jmp {redirect}", redirect = sym redirect);
}

/// # Safety
/// `back` must point to the return address of a compiled function.
unsafe extern "C" fn redirect(cx: &mut Context, result: i64, back: *mut usize) -> i64 {
    if result == i64::MIN || cx.large != 0 {
        cx.hand_on(result);
        let running = RUNNING.load(Ordering::Acquire);
        // SAFETY: compiled code only runs while `running` lives. The handler belongs to the same
        // call, and expects the same registers and the same stack.
        unsafe {
            if let Some(handler) = (*running).versions.handler(*back) {
                *back = handler;
            }
        }
    }
    result
}

/// The system calls this when an instruction couldn't run.
extern "C" fn handler(signal: c_int, details: *const u8, state: *mut u8) {
    let running = RUNNING.load(Ordering::Acquire);
    // SAFETY: the system passes valid pointers, and `running` lives while it is set.
    unsafe {
        let registers = Registers::of(state);
        let at = registers.read(PC);
        if running.is_null() || !(*running).code.iter().any(|code| code.contains(&at)) {
            // This is a mistake in Typhon itself, so the program crashes as it would without a
            // handler.
            sigaction(signal, &Action { flags: 0, ..Action::new(0) }, null_mut());
            return;
        }
        let fault = details.add(FAULT_ADDRESS).cast::<usize>().read();
        let is_access = signal == SIGSEGV || signal == SIGBUS;
        (*running).stop = Some(Stop {
            at,
            frame: registers.read(FP),
            link: LINK.map_or(0, |link| registers.read(link)),
            stack: registers.read(SP),
            overflow: is_access && (*running).guard.contains(&fault),
            failure: (*(*running).context).failure(),
            message: None,
            told: vec![],
            is_held: false,
            last_line: String::new(),
        });
        // The program continues in `leave`, which only needs the context's register. Compiled code
        // never changes that register.
        registers.write(PC, leave as unsafe extern "C" fn() as usize);
    }
}

/// The registers of an interrupted program, as the system saved them.
struct Registers(*mut u8);

impl Registers {
    /// # Safety
    /// `state` must be the third argument of a signal handler.
    unsafe fn of(state: *mut u8) -> Registers {
        #[cfg(target_os = "macos")]
        // SAFETY: on macOS, the state has a pointer to the registers.
        return unsafe { Registers(state.add(48).cast::<*mut u8>().read()) };
        #[cfg(target_os = "linux")]
        Registers(state)
    }

    unsafe fn read(&self, offset: usize) -> usize {
        // SAFETY: the offsets below are where the system keeps these registers.
        unsafe { self.0.add(offset).cast::<usize>().read() }
    }

    unsafe fn write(&self, offset: usize, value: usize) {
        // SAFETY: the offsets below are where the system keeps these registers.
        unsafe { self.0.add(offset).cast::<usize>().write(value) }
    }
}

// The offsets of the frame pointer, the stack pointer, the address of the instruction and, on ARM,
// the return address.
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const REGISTERS: [usize; 4] = [248, 264, 272, 256];
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const REGISTERS: [usize; 4] = [416, 432, 440, 424];
#[cfg(target_arch = "aarch64")]
const LINK: Option<usize> = Some(REGISTERS[3]);

#[cfg(all(target_os = "macos", target_arch = "x86_64"))]
const REGISTERS: [usize; 3] = [64, 72, 144];
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const REGISTERS: [usize; 3] = [120, 160, 168];
#[cfg(target_arch = "x86_64")]
const LINK: Option<usize> = None;

const FP: usize = REGISTERS[0];
const SP: usize = REGISTERS[1];
const PC: usize = REGISTERS[2];

/// Switches to a stack that ends at `stack`, and calls `entry` with the context.
///
/// # Safety
/// See [`Machine::run`].
#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn enter(context: *mut Context, entry: usize, stack: usize) {
    naked_asm!(
        "stp x29, x30, [sp, #-160]!",
        "stp x19, x20, [sp, #16]",
        "stp x21, x22, [sp, #32]",
        "stp x23, x24, [sp, #48]",
        "stp x25, x26, [sp, #64]",
        "stp x27, x28, [sp, #80]",
        "stp d8, d9, [sp, #96]",
        "stp d10, d11, [sp, #112]",
        "stp d12, d13, [sp, #128]",
        "stp d14, d15, [sp, #144]",
        "mov x9, sp",
        "str x9, [x0]",
        "mov x21, x0",
        "mov sp, x2",
        // The first frame has no caller.
        "mov x29, #0",
        "blr x1",
        "b {leave}",
        leave = sym leave,
    )
}

/// Returns to where [`enter`] was called.
#[cfg(target_arch = "aarch64")]
#[unsafe(naked)]
unsafe extern "C" fn leave() {
    naked_asm!(
        "ldr x9, [x21]",
        "mov sp, x9",
        "ldp x19, x20, [sp, #16]",
        "ldp x21, x22, [sp, #32]",
        "ldp x23, x24, [sp, #48]",
        "ldp x25, x26, [sp, #64]",
        "ldp x27, x28, [sp, #80]",
        "ldp d8, d9, [sp, #96]",
        "ldp d10, d11, [sp, #112]",
        "ldp d12, d13, [sp, #128]",
        "ldp d14, d15, [sp, #144]",
        "ldp x29, x30, [sp], #160",
        "ret",
    )
}

/// The same for code of the runtime, where the context can be in any register.
///
/// # Safety
/// The program must have been entered.
#[unsafe(naked)]
unsafe extern "C" fn leave_with(context: *mut Context) -> ! {
    #[cfg(target_arch = "aarch64")]
    naked_asm!("mov x21, x0", "b {leave}", leave = sym leave);
    #[cfg(target_arch = "x86_64")]
    naked_asm!("mov r15, rdi", "jmp {leave}", leave = sym leave);
}

/// # Safety
/// See [`Machine::run`].
#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C" fn enter(context: *mut Context, entry: usize, stack: usize) {
    naked_asm!(
        "push rbp",
        "push rbx",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "mov [rdi], rsp",
        "mov r15, rdi",
        "mov rsp, rdx",
        "xor ebp, ebp",
        "call rsi",
        "jmp {leave}",
        leave = sym leave,
    )
}

#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
unsafe extern "C" fn leave() {
    naked_asm!("mov rsp, [r15]", "pop r15", "pop r14", "pop r13", "pop r12", "pop rbx", "pop rbp", "ret",)
}

const _: () = assert!(GUARD.is_multiple_of(PAGE) && STACK.is_multiple_of(PAGE));
