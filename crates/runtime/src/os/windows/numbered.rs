//! The calls that take only numbers. The library knows what each of these numbers means.

use super::*;

#[link(name = "ucrtbase", kind = "raw-dylib")]
unsafe extern "C" {
    safe fn _dup(file: c_int) -> c_int;
    safe fn _dup2(file: c_int, new: c_int) -> c_int;
    safe fn _pipe(files: &mut [c_int; 2], size: u32, flags: c_int) -> c_int;
    safe fn _umask(mode: c_int) -> c_int;
    safe fn _commit(file: c_int) -> c_int;
    safe fn raise(signal: c_int) -> c_int;
    safe fn _cwait(status: &mut c_int, process: isize, action: c_int) -> isize;
    safe fn _locking(file: c_int, mode: c_int, size: c_int) -> c_int;
    safe fn _open_osfhandle(handle: isize, flags: c_int) -> c_int;
    safe fn _heapmin() -> c_int;
    safe fn _kbhit() -> c_int;
    safe fn _getch() -> c_int;
    safe fn _getche() -> c_int;
    safe fn _getwch() -> u16;
    safe fn _getwche() -> u16;
    safe fn _putch(byte: c_int) -> c_int;
    safe fn _putwch(unit: u16) -> u16;
    safe fn _ungetch(byte: c_int) -> c_int;
    safe fn _ungetwch(unit: u16) -> u16;
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    safe fn SetHandleInformation(handle: Handle, which: u32, flags: u32) -> c_int;
    safe fn GetHandleInformation(handle: Handle, flags: &mut u32) -> c_int;
    safe fn GenerateConsoleCtrlEvent(event: u32, group: u32) -> c_int;
    safe fn OpenProcess(access: u32, is_inherited: c_int, id: u32) -> Handle;
    safe fn IsWow64Process2(process: Handle, own: &mut u16, machine: &mut u16) -> c_int;
    safe fn SetErrorMode(mode: u32) -> u32;
    safe fn GetErrorMode() -> u32;
    fn GetComputerNameExW(kind: u32, to: *mut u16, size: &mut u32) -> c_int;
}

#[link(name = "advapi32", kind = "raw-dylib")]
unsafe extern "system" {
    fn GetUserNameW(to: *mut u16, size: &mut u32) -> c_int;
    fn RegEnumKeyExW(
        root: usize,
        index: u32,
        name: *mut u16,
        size: &mut u32,
        reserved: *mut u32,
        class: *mut u16,
        class_size: *mut u32,
        changed: *mut i64,
    ) -> u32;
    fn RegGetValueW(
        root: usize,
        key: Start,
        name: Start,
        kinds: u32,
        kind: *mut u32,
        to: *mut u16,
        size: &mut u32,
    ) -> u32;
}

#[link(name = "version", kind = "raw-dylib")]
unsafe extern "system" {
    fn GetFileVersionInfoSizeW(file: Start, ignored: *mut u32) -> u32;
    fn GetFileVersionInfoW(file: Start, ignored: u32, size: u32, to: *mut c_void) -> c_int;
    fn VerQueryValueW(facts: *const c_void, what: Start, to: &mut *const u32, size: &mut u32) -> c_int;
}

/// What the system says about a process: its result, an address, a set of processors, a priority,
/// its number, and that of the process that started it.
type Facts = [usize; 6];

#[link(name = "rpcrt4", kind = "raw-dylib")]
unsafe extern "system" {
    safe fn UuidCreateSequential(to: &mut [u8; 16]) -> i32;
}

/// The version of the system.
#[repr(C)]
struct Version {
    size: u32,
    /// The three parts of its number, and what kind of Windows it is.
    parts: [u32; 4],
    service_pack: [u16; 128],
    service_pack_parts: [u16; 2],
    suites: u16,
    product: u8,
    reserved: u8,
}

#[link(name = "ntdll", kind = "raw-dylib")]
unsafe extern "system" {
    safe fn RtlGetVersion(version: &mut Version) -> i32;
    fn NtQueryInformationProcess(process: Handle, what: u32, to: &mut Facts, size: u32, needed: *mut u32) -> i32;
}

/// Other programs get a file with this flag.
const INHERITED: u32 = 1;

/// Sets whether the programs that this one starts get a file.
pub fn inherit(file: c_int, is_inherited: bool) -> c_int {
    let Some(handle) = handle_of(file) else { return fail_with(BAD_FILE) };
    by_system(SetHandleInformation(handle, INHERITED, if is_inherited { INHERITED } else { 0 }))
}

/// 0 if the programs that this one starts get a file, or else 1.
fn keeps(file: c_int) -> c_int {
    let mut flags = 0;
    match handle_of(file) {
        None => fail_with(BAD_FILE),
        Some(handle) if GetHandleInformation(handle, &mut flags) == 0 => failed(),
        Some(_) => (flags & INHERITED == 0).into(),
    }
}

/// Another number for a file. Programs that this one starts don't get it.
fn duplicate(file: c_int) -> c_int {
    let new = by_library(_dup(file));
    if new >= 0 {
        inherit(new, false);
    }
    new
}

/// Makes a pipe that other programs don't get, with room for this many bytes, or as many as usual.
/// The numbers of its ends are in the two halves of the result.
fn new_pipe(room: u32) -> i64 {
    let mut files = [0; 2];
    if by_library(_pipe(&mut files, room, CLOSE_ON_EXEC | BINARY)) < 0 {
        return -1;
    }
    i64::from(files[0]) | i64::from(files[1]) << 32
}

/// Ends a process, whose exit code will be the number of the signal. The first two are for all
/// programs that share a console.
fn kill(process: c_int, signal: c_int) -> c_int {
    const ANYTHING: u32 = 0x1F_FFFF;
    if let 0 | 1 = signal {
        return by_system(GenerateConsoleCtrlEvent(signal as u32, process as u32));
    }
    let process = OpenProcess(ANYTHING, 0, process as u32);
    if process.is_null() {
        return failed();
    }
    processes::end(Open(process).0 as i64, signal as u32)
}

/// Waits for a process. Its number and its exit code are in the two halves of the result.
fn wait_for(process: i64, options: c_int) -> i64 {
    let mut status = 0;
    let found = by_library(_cwait(&mut status, process as isize, options) as i64);
    if found < 0 { found } else { found << 32 | i64::from(status as u32) }
}

/// The number of the process that started this one.
fn parent() -> i64 {
    let mut facts = Facts::default();
    // SAFETY: the size is that of `facts`.
    unsafe { NtQueryInformationProcess(GetCurrentProcess(), 0, &mut facts, size_of::<Facts>() as u32, null_mut()) };
    facts[5] as i64
}

/// The name of the user.
fn login() -> Option<String> {
    let mut name = [0; 257];
    let mut size = name.len() as u32;
    // SAFETY: the pointer and the size describe the buffer.
    if unsafe { GetUserNameW(name.as_mut_ptr(), &mut size) } == 0 {
        failed();
        return None;
    }
    Some(until_zero(&name))
}

/// The number of the version of the system with all that belongs to it.
fn version() -> String {
    let mut version = Version {
        size: size_of::<Version>() as u32,
        parts: [0; 4],
        service_pack: [0; 128],
        service_pack_parts: [0; 2],
        suites: 0,
        product: 0,
        reserved: 0,
    };
    RtlGetVersion(&mut version);
    let [major, minor, build, kind] = version.parts;
    let [large, small] = version.service_pack_parts;
    let Version { suites, product, .. } = version;
    let service_pack = until_zero(&version.service_pack);
    let [first, second, third] = version_of("kernel32.dll");
    format!(
        "{major}\0{minor}\0{build}\0{kind}\0{service_pack}\0{large}\0{small}\0{suites}\0{product}\0{first}\0{second}\0{third}"
    )
}

/// The first three parts of the version of the product that a library belongs to.
fn version_of(library: &str) -> [u32; 3] {
    let (name, root) = (Path::from(library), Path::from("\\"));
    let (mut found, mut size) = (null(), 0);
    // SAFETY: `facts` has as much room as the system asks for and lives until its numbers are read,
    // and what is found there starts with 13 numbers.
    unsafe {
        let mut facts = vec![0u8; GetFileVersionInfoSizeW(name.start(), null_mut()) as usize];
        let start = facts.as_mut_ptr().cast();
        if GetFileVersionInfoW(name.start(), 0, facts.len() as u32, start) == 0
            || VerQueryValueW(start, root.start(), &mut found, &mut size) == 0
        {
            return [0; 3];
        }
        let (high, low) = (found.add(4).read_unaligned(), found.add(5).read_unaligned());
        [high >> 16, high & 0xFFFF, low >> 16]
    }
}

/// The name of this computer.
fn computer() -> Option<String> {
    const FULL_NAME: u32 = 5;
    let mut name = [0; 256];
    let mut size = name.len() as u32;
    // SAFETY: the pointer and the size describe the buffer.
    if unsafe { GetComputerNameExW(FULL_NAME, name.as_mut_ptr(), &mut size) } == 0 {
        failed();
        return None;
    }
    Some(until_zero(&name))
}

/// The name of the processor, also of one that only imitates another one for this program.
fn machine() -> &'static str {
    const ARM64: u16 = 0xAA64;
    let (mut own, mut machine) = (0, 0);
    IsWow64Process2(GetCurrentProcess(), &mut own, &mut machine);
    if machine == ARM64 { "ARM64" } else { "AMD64" }
}

/// The part of the registry about this computer.
const THIS_COMPUTER: usize = 0x8000_0002_u32.cast_signed() as usize;
/// The part of the registry about kinds of files.
const KINDS: usize = 0x8000_0000_u32.cast_signed() as usize;

/// The ends of the names of files with the kinds of data that the registry knows for them.
fn kinds_of_files() -> String {
    const NO_MORE: u32 = 259;
    let mut all: Vec<String> = vec![];
    for index in 0.. {
        let mut name = [0; 256];
        let mut size = name.len() as u32;
        // SAFETY: the pointer and the size describe the buffer.
        let failure = unsafe {
            RegEnumKeyExW(KINDS, index, name.as_mut_ptr(), &mut size, null_mut(), null_mut(), null_mut(), null_mut())
        };
        if failure == NO_MORE {
            break;
        }
        let end = until_zero(&name);
        if failure == 0 && end.starts_with('.') {
            let kind = registered(KINDS, &end, "Content Type");
            all.extend((!kind.is_empty()).then_some([end, kind]).into_iter().flatten());
        }
    }
    all.join("\0")
}

/// A text of the registry, or nothing.
fn registered(part: usize, key: &str, name: &str) -> String {
    const TEXTS: u32 = 2;
    let mut text = [0; 512];
    let mut size = size_of_val(&text) as u32;
    let (key, name) = (Path::from(key), Path::from(name));
    // SAFETY: the pointer and the size describe the buffer.
    let failure =
        unsafe { RegGetValueW(part, key.start(), name.start(), TEXTS, null_mut(), text.as_mut_ptr(), &mut size) };
    if failure == 0 { until_zero(&text) } else { String::new() }
}

/// The address of a network card.
fn network_card() -> String {
    let mut number = [0; 16];
    // There is a number even if no card has an address.
    UuidCreateSequential(&mut number);
    number[10..].iter().map(|byte| format!("{byte:02x}")).collect()
}

/// What the registry knows about the processor, and the text for it.
fn processor() -> String {
    let key = "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0";
    format!("{}, {}", registered(THIS_COMPUTER, key, "Identifier"), registered(THIS_COMPUTER, key, "VendorIdentifier"))
}

/// The next key that somebody presses, which can be shown. It is a byte or a unit of UTF-16.
fn key(how: c_int) -> i64 {
    match how {
        0 => _getch().into(),
        1 => _getche().into(),
        2 => _getwch().into(),
        _ => _getwche().into(),
    }
}

/// Puts back a byte or a unit, as if somebody had pressed that key.
fn put_back(is_wide: bool, letter: c_int) -> c_int {
    let is_full = if is_wide { _ungetwch(letter as u16) == u16::MAX } else { _ungetch(letter) < 0 };
    if is_full { by_library(-1) } else { 0 }
}

/// Whether a call waits for a process, a device, a signal, or somebody who presses a key.
pub fn waits(what: i64) -> bool {
    matches!(what, 6 | 16 | 40 | 48 | 51)
}

pub fn call(what: i64, a: i64, b: i64) -> i64 {
    let (first, second) = (a as c_int, b as c_int);
    match what {
        0 => close(first).into(),
        1 => duplicate(first).into(),
        2 => by_library(_dup2(first, second)).into(),
        3 => new_pipe(first as u32),
        4 => kill(first, second).into(),
        6 => wait_for(a, second),
        11 => parent(),
        15 => _umask(first).into(),
        16 => by_library(_commit(first)).into(),
        17 => cut(first, b).into(),
        19 => is_terminal(first).into(),
        20 => keeps(first).into(),
        24 => inherit(first, second == 0).into(),
        36 => by_library(raise(first)).into(),
        39 => meaning(first).into(),
        40 => by_library(_locking(first, (b >> 32) as c_int, second)).into(),
        41 => by_library(_setmode(first, second)).into(),
        42 => by_library(_open_osfhandle(a as isize, second)).into(),
        43 => handle_of(first).map_or_else(|| fail_with(BAD_FILE).into(), |handle| handle as i64),
        44 => by_library(_heapmin()).into(),
        45 => SetErrorMode(first as u32).into(),
        46 => GetErrorMode().into(),
        47 => _kbhit().into(),
        48 => key(first),
        49 if first == 0 => _putch(second).into(),
        49 => _putwch(second as u16).into(),
        50 => put_back(first != 0, second).into(),
        51 => processes::result_of(a, b),
        52 => processes::number_of(a),
        53 => processes::end(a, second as u32).into(),
        54 => processes::forget(a),
        _ => unreachable!("the library doesn't use this here"),
    }
}

/// What a failure or a signal means, the name of the user, or what is known about this computer.
pub fn say(what: i64, number: c_int) -> Option<String> {
    const WINDOWS: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion";
    match what {
        0 => return Some(explain(number)),
        2 => return login(),
        3 => return Some(version()),
        4 => return computer(),
        5 => return Some(machine().into()),
        6 => return Some(registered(THIS_COMPUTER, WINDOWS, "CurrentType")),
        7 => return Some(registered(THIS_COMPUTER, WINDOWS, "EditionId")),
        8 => return Some(processor()),
        9 => return Some(if cfg!(target_arch = "aarch64") { "ARM64" } else { "AMD64" }.into()),
        10 => return Some(network_card()),
        11 => return Some(times::zone()),
        12 => return Some(kinds_of_files()),
        _ => {}
    }
    let name = match number {
        2 => "Interrupt",
        4 => "Illegal instruction",
        8 => "Floating-point exception",
        11 => "Segmentation fault",
        15 => "Terminated",
        22 => "Aborted",
        _ => {
            fail_with(WRONG_ARGUMENT);
            return None;
        }
    };
    Some(name.into())
}
