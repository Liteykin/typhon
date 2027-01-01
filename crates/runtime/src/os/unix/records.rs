//! Records of the system: terminals, limits, times, signals and users.

use super::{Path, fail_with, ioctl, text_at};
use crate::late::late;
use alloc::{format, string::String, vec, vec::Vec};
use core::ffi::{CStr, c_char, c_int, c_uint, c_ulong, c_void};

/// More than any record needs that the library asks for.
pub const LARGEST: usize = 1024;

/// Where a user has a text about them, their folder and their shell.
const TEXTS: [usize; 3] = if cfg!(target_os = "macos") { [40, 48, 56] } else { [24, 32, 40] };

unsafe extern "C" {
    fn fcntl(file: c_int, what: c_int, ...) -> c_int;
}

late! {
    safe fn getpwnam(name: Path) -> *const u8;
    safe fn getpwuid(number: c_uint) -> *const u8;
    safe fn getpwent() -> *const u8;
    safe fn setpwent();
    safe fn endpwent();
    safe fn getgrnam(name: Path) -> *const u8;
    safe fn getgrgid(number: c_uint) -> *const u8;
    safe fn getgrent() -> *const u8;
    safe fn setgrent();
    safe fn endgrent();
}

late! {
    fn tcgetattr(file: c_int, record: *mut c_void) -> c_int;
    fn tcsetattr(file: c_int, when: c_int, record: *const c_void) -> c_int;
    fn getrusage(who: c_int, record: *mut c_void) -> c_int;
    fn getrlimit(what: c_int, record: *mut c_void) -> c_int;
    fn setrlimit(what: c_int, record: *const c_void) -> c_int;
    fn getitimer(which: c_int, record: *mut c_void) -> c_int;
    fn setitimer(which: c_int, record: *const c_void, old: *mut c_void) -> c_int;
    fn sigprocmask(how: c_int, record: *const c_void, old: *mut c_void) -> c_int;
    fn sigwait(record: *const c_void, number: *mut c_int) -> c_int;
    fn sigpending(record: *mut c_void) -> c_int;
}

/// Reads a record, or changes something with the one in `own`. If there was an old one, it is there
/// afterwards. Returns a negative number after a failure.
pub fn with_record(what: i64, first: c_int, second: i64, own: &mut Vec<u8>) -> c_int {
    assert!(own.len() >= LARGEST, "there is too little room for a record");
    let mut old = vec![0u8; LARGEST];
    let (record, other) = (own.as_mut_ptr().cast::<c_void>(), old.as_mut_ptr().cast::<c_void>());
    // SAFETY: there is room for the largest of these records at both places. A request that needs
    // more than what the program gives it is one that Python can't make either.
    let result = unsafe {
        match what {
            0 => tcgetattr(first, record),
            1 => tcsetattr(first, second as c_int, record),
            2 => getrusage(first, record),
            3 => getrlimit(first, record),
            4 => setrlimit(first, record),
            5 => ioctl(first, second as c_ulong, record),
            6 => fcntl(first, second as c_int, record),
            7 => getitimer(first, record),
            8 => setitimer(first, record, other),
            9 => sigprocmask(first, record, other),
            10 => sigpending(record),
            _ => match sigwait(record, other.cast()) {
                0 => 0,
                failure => fail_with(failure),
            },
        }
    };
    if matches!(what, 8 | 9 | 11) {
        *own = old;
    }
    result
}

/// Something with a file that takes one number.
pub fn control(is_device: bool, file: c_int, what: i64, argument: i64) -> c_int {
    // SAFETY: what is behind an address that a program makes up is up to it, as in Python.
    unsafe {
        match is_device {
            true => ioctl(file, what as c_ulong, argument),
            false => fcntl(file, what as c_int, argument),
        }
    }
}

/// The text whose address is at a place in a record.
///
/// # Safety
/// There must be the address of a text, or null.
unsafe fn text(at: *const u8, place: usize) -> String {
    // SAFETY: the caller promises this.
    unsafe { text_at(at.add(place).cast::<*const c_char>().read()) }.unwrap_or_default()
}

/// # Safety
/// There must be a number.
unsafe fn number(at: *const u8, place: usize) -> u32 {
    // SAFETY: the caller promises this.
    unsafe { at.add(place).cast::<u32>().read() }
}

/// The texts of a user with a zero between them, and the numbers of the user and the group. The
/// text is empty if there is no such user.
///
/// # Safety
/// It must be null, or what the system says about one.
unsafe fn user(at: *const u8) -> String {
    if at.is_null() {
        return String::new();
    }
    // SAFETY: the layouts are those of `pwd.h`.
    unsafe {
        let [about, folder, shell] = TEXTS.map(|place| text(at, place));
        let (name, password) = (text(at, 0), text(at, 8));
        format!("{name}\0{password}\0{}\0{}\0{about}\0{folder}\0{shell}", number(at, 16), number(at, 20))
    }
}

/// The same for a group and the names of its members.
///
/// # Safety
/// It must be null, or what the system says about one.
unsafe fn group(at: *const u8) -> String {
    if at.is_null() {
        return String::new();
    }
    // SAFETY: the layout is the one of `grp.h`, and the names end with a null pointer.
    unsafe {
        let mut parts = vec![text(at, 0), text(at, 8), format!("{}", number(at, 16))];
        let mut names = at.add(24).cast::<*const *const c_char>().read();
        while !names.is_null() && !(*names).is_null() {
            parts.push(CStr::from_ptr(*names).to_string_lossy().into_owned());
            names = names.add(1);
        }
        parts.join("\0")
    }
}

pub fn user_with_name(name: &CStr) -> String {
    // SAFETY: it stays until the next call.
    unsafe { user(getpwnam(name.into())) }
}

pub fn user_with_number(number: u32) -> String {
    // SAFETY: it stays until the next call.
    unsafe { user(getpwuid(number)) }
}

pub fn all_users() -> Vec<String> {
    setpwent();
    // SAFETY: each of them stays until the next call.
    let next = || Some(unsafe { user(getpwent()) }).filter(|user| !user.is_empty());
    let all = core::iter::from_fn(next).collect();
    endpwent();
    all
}

pub fn group_with_name(name: &CStr) -> String {
    // SAFETY: it stays until the next call.
    unsafe { group(getgrnam(name.into())) }
}

pub fn group_with_number(number: u32) -> String {
    // SAFETY: it stays until the next call.
    unsafe { group(getgrgid(number)) }
}

pub fn all_groups() -> Vec<String> {
    setgrent();
    // SAFETY: each of them stays until the next call.
    let next = || Some(unsafe { group(getgrent()) }).filter(|group| !group.is_empty());
    let all = core::iter::from_fn(next).collect();
    endgrent();
    all
}
