//! Calls to macOS and Linux.
//!
//! The functions are declared here, so that a hundred lines don't need the `libc` crate as a
//! dependency. Most of them are safe for all arguments, because the types say what the system
//! expects. The others are called with slices here, so that a size is never wrong.

use super::{Access, MOST_AT_ONCE, signals, write_all};
use crate::late::late;
use alloc::{format, string::String, vec, vec::Vec};
use core::cell::Cell;
use core::ffi::{CStr, c_char, c_int, c_ulong, c_void};
use core::marker::PhantomData;
use core::mem::MaybeUninit;
use core::ptr::{self, NonNull};

pub mod direct;
pub mod events;
pub mod faults;
pub mod frames;
pub mod languages;
pub mod logs;
pub mod numbered;
pub mod processes;
pub mod records;
pub mod shared;
pub mod sockets;
pub mod stacks;
pub mod triggers;

/// The name of the system in Python.
pub const NAME: &str = if cfg!(target_os = "macos") { "darwin" } else { "linux" };

/// What ends a line of a text file.
pub const LINE_END: &str = "\n";

/// How much free stack a function must have before it calls a routine.
pub const STACK_RESERVE: usize = 32 << 10;

/// Faults have a stack of their own.
pub const FAULTS_NEED_STACK: bool = false;

#[cfg(target_os = "macos")]
mod system {
    use super::*;

    /// The flags for new memory that is private to the program, comes from no file, and only takes
    /// up space where it is touched.
    pub const NEW_MEMORY: c_int = 0x2 | FROM_NO_FILE | 0x40;
    pub const FROM_NO_FILE: c_int = 0x1000;

    pub const APPEND: c_int = 0x8;
    pub const CREATE: c_int = 0x200;
    pub const TRUNCATE: c_int = 0x400;
    pub const ONLY_NEW: c_int = 0x800;
    pub const CLOSE_ON_EXEC: c_int = 0x100_0000;

    /// The clocks of [`time_of`].
    pub const CLOCKS: [c_int; 4] = [0, 8, 12, 16];
    pub const PROCESSORS: c_int = 58;
    /// The offset and the size of each of [`Details::numbers`], in bytes.
    pub const NUMBERS: [(usize, usize); 7] = [(4, 2), (8, 8), (0, 4), (6, 2), (16, 4), (20, 4), (96, 8)];
    /// The offsets of [`Details::times`].
    pub const TIMES: [usize; 3] = [32, 48, 64];
    /// The number for paths that are relative to the current folder.
    pub const HERE: c_int = -2;
    /// For what is about a link itself, and not about its target.
    pub const LINK_ITSELF: c_int = 0x20;
    /// The offset of the name in an entry of a folder.
    pub const ENTRY_NAME: usize = 21;
    pub const TERMINAL_SIZE: c_ulong = 0x4008_7468;

    /// Texts that the system keeps for the program, with a null pointer after the last one.
    #[repr(transparent)]
    struct Kept(*const *const c_char);

    impl Kept {
        fn all(&self) -> Vec<Vec<u8>> {
            let text = |index| {
                // SAFETY: only the system makes these, and nothing after the null pointer is read.
                let text = unsafe { *self.0.add(index) };
                // SAFETY: each of them ends with a zero, and none of them changes.
                (!text.is_null()).then(|| unsafe { CStr::from_ptr(text) }.to_bytes().to_vec())
            };
            (0..).map_while(text).collect()
        }
    }

    /// The name and the arguments that the program was started with.
    pub fn arguments() -> Vec<Vec<u8>> {
        unsafe extern "C" {
            safe fn _NSGetArgv() -> &'static Kept;
        }
        _NSGetArgv().all()
    }

    /// All variables of the environment, as `name=value`.
    pub fn variables() -> Vec<Vec<u8>> {
        unsafe extern "C" {
            safe fn _NSGetEnviron() -> &'static Kept;
        }
        _NSGetEnviron().all()
    }
}

#[cfg(target_os = "linux")]
mod system {
    use super::*;
    use crate::os::{open_file, read_more, read_to};

    pub const NEW_MEMORY: c_int = 0x2 | FROM_NO_FILE | 0x4000;
    pub const FROM_NO_FILE: c_int = 0x20;

    pub const APPEND: c_int = 0o2000;
    pub const CREATE: c_int = 0o100;
    pub const TRUNCATE: c_int = 0o1000;
    pub const ONLY_NEW: c_int = 0o200;
    pub const CLOSE_ON_EXEC: c_int = 0o200_0000;

    pub const CLOCKS: [c_int; 4] = [0, 1, 2, 3];
    pub const PROCESSORS: c_int = 84;
    const TYPE: usize = if cfg!(target_arch = "x86_64") { 24 } else { 16 };
    const LINKS: (usize, usize) = if cfg!(target_arch = "x86_64") { (16, 8) } else { (20, 4) };
    const USER: usize = if cfg!(target_arch = "x86_64") { 28 } else { 24 };
    pub const NUMBERS: [(usize, usize); 7] = [(TYPE, 4), (8, 8), (0, 8), LINKS, (USER, 4), (USER + 4, 4), (48, 8)];
    pub const TIMES: [usize; 3] = [72, 88, 104];
    pub const HERE: c_int = -100;
    pub const LINK_ITSELF: c_int = 0x100;
    pub const ENTRY_NAME: usize = 19;
    pub const TERMINAL_SIZE: c_ulong = 0x5413;

    /// The name and the arguments that the program was started with.
    pub fn arguments() -> Vec<Vec<u8>> {
        kept(c"/proc/self/cmdline")
    }

    /// All variables of the environment, as `name=value`.
    pub fn variables() -> Vec<Vec<u8>> {
        kept(c"/proc/self/environ")
    }

    /// The texts in a file of the system, each with a zero after it.
    fn kept(path: &CStr) -> Vec<Vec<u8>> {
        let (file, mut all) = (open_file(path, CLOSE_ON_EXEC, 0), vec![]);
        while read_more(file, &mut all, 4096, read_to) > 0 {}
        close(file);
        let mut texts: Vec<Vec<u8>> = all.split(|&byte| byte == 0).map(<[u8]>::to_vec).collect();
        // Nothing comes after the last zero.
        texts.pop();
        texts
    }
}

pub use system::*;

pub const WRITE_ONLY: c_int = 1;
pub const READ_AND_WRITE: c_int = 2;

pub const FROM_START: c_int = 0;
pub const FROM_HERE: c_int = 1;
pub const FROM_END: c_int = 2;

/// What Python says about a path with a zero.
pub const HAS_ZERO: &str = "embedded null byte";

// Error numbers for files.
pub const NOT_ALLOWED: c_int = 1;
pub const NOT_FOUND: c_int = 2;
pub const BAD_FILE: c_int = 9;
/// What Python says if it should open a number without a file.
pub const NO_FILE: c_int = BAD_FILE;
pub const FORBIDDEN: c_int = 13;
pub const EXISTS: c_int = 17;
pub const NO_FOLDER: c_int = 20;
pub const IS_FOLDER: c_int = 21;
pub const BROKEN_PIPE: c_int = 32;
pub const INTERRUPTED: c_int = 4;
/// Something would have to wait.
pub const BUSY: c_int = if cfg!(target_os = "macos") { 35 } else { 11 };

/// A text that ends with a zero, as the system expects it.
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Path<'p>(*const c_char, PhantomData<&'p CStr>);

impl<'p> From<&'p CStr> for Path<'p> {
    fn from(path: &'p CStr) -> Path<'p> {
        Path(path.as_ptr(), PhantomData)
    }
}

/// A moment, or a length of time.
#[repr(C)]
#[derive(Default)]
pub struct Moment {
    seconds: i64,
    nanoseconds: i64,
}

/// The nanoseconds in a second.
const SECOND: i64 = 1_000_000_000;

impl From<i64> for Moment {
    fn from(nanoseconds: i64) -> Moment {
        Moment { seconds: nanoseconds.div_euclid(SECOND), nanoseconds: nanoseconds.rem_euclid(SECOND) }
    }
}

impl Moment {
    fn all_nanoseconds(&self) -> i64 {
        self.seconds * SECOND + self.nanoseconds
    }
}

/// A date and a time of day, as in C. The sixth number is the offset from UTC. This is more room
/// than any system needs.
#[repr(C)]
pub struct Date([u64; 8]);

/// What the system knows about a file. This is more room than any system needs.
#[repr(C)]
pub struct Details([u64; 32]);

/// An open folder of the C library.
enum Handle {}

// These types say more than those of the standard library, which the tests also contain.
#[allow(suspicious_runtime_symbol_definitions)]
unsafe extern "C" {
    fn mmap(at: *mut u8, size: usize, access: c_int, flags: c_int, file: c_int, offset: i64) -> *mut u8;
    fn mprotect(at: *mut u8, size: usize, access: c_int) -> c_int;
    fn munmap(at: *mut u8, size: usize) -> c_int;

    // A file is only a number here, and the system knows which ones are open.
    pub safe fn close(file: c_int) -> c_int;
    pub safe fn lseek(file: c_int, offset: i64, whence: c_int) -> i64;
    #[link_name = "ftruncate"]
    pub safe fn cut(file: c_int, size: i64) -> c_int;
    safe fn isatty(file: c_int) -> c_int;
    fn open(path: Path, flags: c_int, ...) -> c_int;
    fn read(file: c_int, bytes: *mut c_void, size: usize) -> isize;
    fn write(file: c_int, bytes: *const c_void, size: usize) -> isize;
    fn ioctl(file: c_int, request: c_ulong, ...) -> c_int;

    pub safe fn chdir(path: Path) -> c_int;
    // The mode is a `u16` in some systems, which makes no difference here.
    pub safe fn mkdir(path: Path, mode: c_int) -> c_int;
    pub safe fn rmdir(path: Path) -> c_int;
    pub safe fn unlink(path: Path) -> c_int;
    pub safe fn chmod(path: Path, mode: c_int) -> c_int;
    /// Moves a file. Another one with the new name is gone after that, unless the system refuses it.
    pub safe fn rename(from: Path, to: Path) -> c_int;
    /// The same, but the system never refuses it for that reason.
    #[link_name = "rename"]
    pub safe fn replace(from: Path, to: Path) -> c_int;
    #[link_name = "symlink"]
    safe fn make_link(from: Path, to: Path) -> c_int;
    fn readlink(path: Path, to: *mut u8, size: usize) -> isize;
    fn getcwd(to: *mut u8, size: usize) -> *const c_char;
    #[cfg_attr(all(target_os = "macos", target_arch = "x86_64"), link_name = "stat$INODE64")]
    safe fn stat(path: Path, details: &mut Details) -> c_int;
    #[cfg_attr(all(target_os = "macos", target_arch = "x86_64"), link_name = "lstat$INODE64")]
    safe fn lstat(path: Path, details: &mut Details) -> c_int;
    #[cfg_attr(all(target_os = "macos", target_arch = "x86_64"), link_name = "fstat$INODE64")]
    safe fn fstat(file: c_int, details: &mut Details) -> c_int;
    #[cfg_attr(all(target_os = "macos", target_arch = "x86_64"), link_name = "opendir$INODE64")]
    safe fn opendir(path: Path) -> Option<NonNull<Handle>>;
    #[cfg_attr(all(target_os = "macos", target_arch = "x86_64"), link_name = "readdir$INODE64")]
    fn readdir(folder: NonNull<Handle>) -> *const u8;
    fn closedir(folder: NonNull<Handle>) -> c_int;

    safe fn clock_gettime(clock: c_int, moment: &mut Moment) -> c_int;
    safe fn nanosleep(wanted: &Moment, left: &mut Moment) -> c_int;

    safe fn getpid() -> c_int;
    safe fn sysconf(name: c_int) -> i64;
    safe fn getenv(name: Path) -> *const c_char;
    fn setenv(name: Path, value: Path, replaces: c_int) -> c_int;
    fn unsetenv(name: Path) -> c_int;
    fn getentropy(bytes: *mut u64, size: usize) -> c_int;
    safe fn _exit(code: c_int) -> !;
    #[cfg_attr(target_os = "macos", link_name = "__error")]
    #[cfg_attr(target_os = "linux", link_name = "__errno_location")]
    safe fn errno() -> &'static Cell<c_int>;
}

late! {
    pub safe fn chown(path: Path, user: u32, group: u32) -> c_int;
    pub safe fn lchown(path: Path, user: u32, group: u32) -> c_int;
    pub safe fn mkfifo(path: Path, mode: c_int) -> c_int;
    pub safe fn access(path: Path, mode: c_int) -> c_int;
    pub safe fn link(from: Path, to: Path) -> c_int;
    safe fn clock_getres(clock: c_int, moment: &mut Moment) -> c_int;
    safe fn clock_settime(clock: c_int, moment: &Moment) -> c_int;
    safe fn tzset();
    safe fn localtime_r(seconds: &i64, date: &mut Date) -> *const Date;
    safe fn gmtime_r(seconds: &i64, date: &mut Date) -> *const Date;
    safe fn mktime(date: &mut Date) -> i64;
    safe fn utimensat(folder: c_int, path: Path, times: Option<&[Moment; 2]>, flags: c_int) -> c_int;
}

late! {
    fn strftime(to: *mut u8, size: usize, format: Path, date: &Date) -> usize;
    fn strerror(number: c_int) -> *const c_char;
}

/// The error number of the last system function that failed.
pub fn last_error() -> c_int {
    errno().get()
}

/// Fails for a reason that a function returned, as if the system had set it.
pub fn fail_with(number: c_int) -> c_int {
    errno().set(number);
    -1
}

/// Returns the new priority. That can be -1 too, and then the error number stays 0.
pub fn change_priority(more: c_int) -> c_int {
    errno().set(0);
    processes::nice(more)
}

/// The text for an error number.
pub fn explain(number: c_int) -> String {
    // SAFETY: there is a text for any number, and it stays until the next call.
    unsafe { CStr::from_ptr(strerror(number)) }.to_string_lossy().into_owned()
}

/// The error number of C for that of the system, which is the same here.
pub fn meaning(number: c_int) -> c_int {
    number
}

/// What Python says about an error number.
pub fn describe(number: c_int) -> String {
    format!("[Errno {number}] {}", explain(number))
}

/// The error number in such a message.
pub fn number_in(message: &str) -> Option<c_int> {
    message.strip_prefix("[Errno ")?.split_once(']')?.0.parse().ok()
}

/// A copy of a text of the system, or `None` for a null pointer.
///
/// # Safety
/// The text must end with a zero.
unsafe fn text_at(at: *const c_char) -> Option<String> {
    // SAFETY: the caller promises this.
    (!at.is_null()).then(|| unsafe { CStr::from_ptr(at) }.to_string_lossy().into_owned())
}

/// Opens a file, unless a signal interrupts it. Returns its number, or a negative one after a
/// failure.
pub fn open_once(path: &CStr, flags: c_int, mode: c_int) -> isize {
    // SAFETY: only a mode can come after the flags.
    unsafe { open(path.into(), flags, mode) as isize }
}

pub fn is_terminal(file: c_int) -> bool {
    isatty(file) == 1
}

/// Reads once, unless a signal interrupts it. Returns the number of bytes, or a negative one after
/// a failure. This many are written to the start of `to`.
pub fn read_once(file: c_int, to: &mut [MaybeUninit<u8>]) -> isize {
    // SAFETY: there are at least so many bytes behind the pointer.
    unsafe { read(file, to.as_mut_ptr().cast(), to.len().min(MOST_AT_ONCE)) }
}

/// Writes once, unless a signal interrupts it. Returns the number of bytes, or a negative one after
/// a failure.
pub fn write_once(file: c_int, bytes: &[u8]) -> isize {
    // SAFETY: there are at least so many bytes behind the pointer.
    unsafe { write(file, bytes.as_ptr().cast(), bytes.len().min(MOST_AT_ONCE)) }
}

/// Makes sure that a file has the bytes that the program writes, which is always so here.
pub fn use_bytes(_: c_int) {}

/// Writes text, whose lines end with `\n`. Returns whether that worked.
pub fn write_text(file: c_int, text: &[u8]) -> bool {
    write_all(file, text)
}

/// The number of lines and columns of a terminal, or `None` if the file isn't one.
pub fn size_of_terminal(file: c_int) -> Option<[u16; 2]> {
    let mut size = [0u16; 4];
    // SAFETY: this request writes four such numbers.
    let result = unsafe { ioctl(file, TERMINAL_SIZE, size.as_mut_ptr()) };
    (result == 0).then_some([size[0], size[1]])
}

/// Sets when a file was last read and changed, or the link itself if the path is one and `follows`
/// is `false`. Without `times`, both are the current time.
pub fn set_times(path: &CStr, times: Option<&[Moment; 2]>, follows: bool) -> c_int {
    utimensat(HERE, path.into(), times, if follows { 0 } else { LINK_ITSELF })
}

/// The current folder.
pub fn folder_here() -> Option<String> {
    let mut path = vec![0; 4096];
    // SAFETY: the pointer and the size describe `path`.
    let found = unsafe { getcwd(path.as_mut_ptr(), path.len()) };
    let path = if found.is_null() { None } else { CStr::from_bytes_until_nul(&path).ok() };
    path.map(|path| path.to_string_lossy().into_owned())
}

/// How the texts of objects show where they are.
pub fn shown_address(address: usize) -> String {
    format!("{address:#x}")
}

/// Makes a symbolic link. Here nobody has to know whether it leads to a folder.
pub fn symlink(target: Path, link: Path, _: bool) -> c_int {
    make_link(target, link)
}

/// Whether a path is a junction, which only Windows has.
pub fn is_junction(_: &CStr) -> bool {
    false
}

/// The target of a symbolic link.
pub fn target_of(path: &CStr) -> Option<Vec<u8>> {
    let mut to = vec![0; 4096];
    // SAFETY: the pointer and the size describe `to`.
    let count = unsafe { readlink(path.into(), to.as_mut_ptr(), to.len()) };
    to.truncate(usize::try_from(count).ok()?);
    Some(to)
}

impl Details {
    /// The details of a file, or of the link itself if the path is one and `follows` is `false`.
    pub fn of(path: &CStr, follows: bool) -> Option<Details> {
        let mut details = Details([0; 32]);
        let result = if follows { stat(path.into(), &mut details) } else { lstat(path.into(), &mut details) };
        (result >= 0).then_some(details)
    }

    pub fn of_open(file: c_int) -> Option<Details> {
        let mut details = Details([0; 32]);
        (fstat(file, &mut details) >= 0).then_some(details)
    }

    /// The type and the permissions of the file, its number and the one of its disk, the number of
    /// its names, its user and its group, and its size.
    pub fn numbers(&self) -> [u64; 7] {
        NUMBERS.map(|(at, size)| {
            let mut number = [0; 8];
            number[..size].copy_from_slice(&self.0[at / 8].to_le_bytes()[at % 8..][..size]);
            u64::from_le_bytes(number)
        })
    }

    /// When the file was last read, when it was changed, and when anything about it was, in
    /// nanoseconds.
    pub fn times(&self) -> [i64; 3] {
        TIMES
            .map(|at| [self.0[at / 8], self.0[at / 8 + 1]].map(|part| part as i64))
            .map(|[seconds, nanoseconds]| Moment { seconds, nanoseconds }.all_nanoseconds())
    }
}

/// What is in a folder: a number for the kind of each entry, and its name. `None` after a failure.
pub fn entries(path: &CStr) -> Option<Vec<(u8, Vec<u8>)>> {
    let folder = opendir(path.into())?;
    let mut all = vec![];
    // SAFETY: the folder is open until the end. The name of an entry ends with a zero, and the byte
    // before it is its kind. Both are copied before the next call.
    unsafe {
        loop {
            // Only that tells the end from a failure.
            fail_with(0);
            let entry = readdir(folder);
            if entry.is_null() {
                break;
            }
            let name = entry.add(ENTRY_NAME);
            all.push((*name.sub(1), CStr::from_ptr(name.cast()).to_bytes().to_vec()));
        }
        let failure = last_error();
        closedir(folder);
        fail_with(failure);
        (failure == 0).then_some(all)
    }
}

/// The nanoseconds of a clock: the time of day, one that never goes back, the processor time of the
/// program, or that of its thread.
pub fn time_of(clock: usize) -> i64 {
    let mut moment = Moment::default();
    clock_gettime(CLOCKS[clock], &mut moment);
    moment.all_nanoseconds()
}

/// The nanoseconds of the clock with this number in the system, or how exact it is. This is
/// negative if there is no such clock.
pub fn clock(number: c_int, is_exactness: bool) -> i64 {
    let mut moment = Moment::default();
    let result = match is_exactness {
        true => clock_getres(number, &mut moment),
        false => clock_gettime(number, &mut moment),
    };
    if result < 0 { -1 } else { moment.all_nanoseconds() }
}

/// Sets the clock with this number in the system. This is negative if that isn't possible.
pub fn set_clock(number: c_int, nanoseconds: i64) -> i64 {
    clock_settime(number, &Moment::from(nanoseconds)).into()
}

/// Waits this long, or until the program has to look at a signal. Returns whether there is one.
pub fn sleep(nanoseconds: i64) -> bool {
    let mut wanted = Moment::from(nanoseconds);
    let mut left = Moment::default();
    let result = signals::wait_until_signal(|| {
        let result = nanosleep(&wanted, &mut left);
        core::mem::swap(&mut wanted, &mut left);
        result as isize
    });
    result < 0 && signals::has_come()
}

impl Date {
    /// The date this many seconds after the start of 1970, in UTC or in the local time zone.
    pub fn at(seconds: i64, is_local: bool) -> Date {
        let mut date = Date([0; 8]);
        if is_local {
            tzset();
            localtime_r(&seconds, &mut date);
        } else {
            gmtime_r(&seconds, &mut date);
        }
        date
    }

    /// The seconds after the start of 1970 for what the clocks of the local time zone show, where
    /// they show the same as those of UTC do after `seconds`. `is_summer` says whether they are
    /// ahead of the rest of the year, and is negative if nobody knows.
    pub fn back(seconds: i64, is_summer: i64) -> i64 {
        let mut date = Date::at(seconds, false);
        date.0[4] = is_summer as i32 as u32 as u64;
        mktime(&mut date)
    }

    /// Whether the clocks are ahead of the rest of the year.
    pub fn is_summer(&self) -> bool {
        self.0[4] as i32 > 0
    }

    /// How many seconds it is ahead of UTC.
    pub fn offset(&self) -> i64 {
        self.0[5] as i64
    }

    /// Writes it in the given format. Returns the number of bytes, or 0 if there is too little
    /// room.
    pub fn write(&self, to: &mut [u8], format: &CStr) -> usize {
        // SAFETY: the pointer and the size describe `to`, and the system has made the date.
        unsafe { strftime(to.as_mut_ptr(), to.len(), format.into(), self) }
    }
}

/// The id of this process.
pub fn process() -> i64 {
    getpid().into()
}

/// The number of processors.
pub fn processors() -> i64 {
    sysconf(PROCESSORS)
}

/// What the processor can do, as the bits that Linux has for it.
#[cfg(all(target_arch = "aarch64", target_os = "linux"))]
pub fn processor() -> u64 {
    unsafe extern "C" {
        safe fn getauxval(name: c_ulong) -> c_ulong;
    }
    getauxval(16)
}

/// A number of the system, such as how many files a process can have.
pub fn setting(name: c_int) -> i64 {
    sysconf(name)
}

/// A random number from the system.
#[cold]
pub fn random() -> u64 {
    let mut number = 0;
    // SAFETY: this writes 8 bytes. If it fails, the number stays 0, which works too.
    unsafe { getentropy(&raw mut number, 8) };
    number
}

/// Sets the local time zone of the process, or takes a set one away.
pub fn set_zone(name: Option<&CStr>) {
    set_variable(c"TZ", name);
    tzset();
}

/// Changes a variable of the environment for the C library, or takes it away.
pub fn set_variable(name: &CStr, value: Option<&CStr>) {
    // SAFETY: only this thread uses the environment.
    unsafe {
        match value {
            Some(value) => setenv(name.into(), value.into(), 1),
            None => unsetenv(name.into()),
        }
    };
}

/// Whether the environment has this variable.
pub fn has_variable(name: &CStr) -> bool {
    !getenv(name.into()).is_null()
}

/// Ends the program.
pub fn leave(code: i32) -> ! {
    // The C library has nothing left to do, because nothing is written with it.
    _exit(code)
}

fn number_for(access: Access) -> c_int {
    match access {
        Access::Nothing => 0,
        Access::Change => 3,
        Access::Run => 5,
    }
}

/// New memory full of zeros. It only takes up space where it is touched. This is a null pointer if
/// there is none left.
pub fn new_memory(size: usize, access: Access) -> *mut u8 {
    // SAFETY: a new mapping doesn't touch any existing memory.
    let start = unsafe { mmap(ptr::null_mut(), size, number_for(access), NEW_MEMORY, -1, 0) };
    if start.addr() == usize::MAX { ptr::null_mut() } else { start }
}

/// Changes what the program may do with whole pages of such memory. Returns whether that worked.
///
/// # Safety
/// Nothing may use the memory in another way after this.
pub unsafe fn allow(start: *mut u8, size: usize, access: Access) -> bool {
    // SAFETY: the caller promises this.
    unsafe { mprotect(start, size, number_for(access)) == 0 }
}

/// # Safety
/// It must be all of what [`new_memory`] returned, and nothing may use it any more.
pub unsafe fn free_memory(start: *mut u8, size: usize) {
    // SAFETY: the caller promises this.
    unsafe { munmap(start, size) };
}

/// Makes sure that the processor sees newly written code.
pub fn publish_code(start: *const u8, size: usize) {
    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    {
        unsafe extern "C" {
            fn sys_icache_invalidate(start: *const u8, size: usize);
        }
        // SAFETY: the range is mapped memory that was just written.
        unsafe { sys_icache_invalidate(start, size) }
    }
    #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
    {
        unsafe extern "C" {
            fn __clear_cache(start: *const u8, end: *const u8);
        }
        // SAFETY: the range is mapped memory that was just written.
        unsafe { __clear_cache(start, start.add(size)) }
    }
    #[cfg(target_arch = "x86_64")]
    let _ = (start, size);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::os::{open_file, read_more, read_to};

    #[test]
    fn more_bytes_than_the_system_takes_at_once() {
        let nothing = open_file(c"/dev/null", READ_AND_WRITE, 0);
        let mut found = vec![];
        assert_eq!(read_more(nothing, &mut found, MOST_AT_ONCE + 1, read_to), 0);
        // Nobody looks at these zeros, so they need no memory.
        let written = write_once(nothing, &vec![0; MOST_AT_ONCE + 1]);
        // Linux stops at the last whole page before that.
        assert!((1..=MOST_AT_ONCE as isize).contains(&written), "{written}");
        close(nothing);
    }
}
