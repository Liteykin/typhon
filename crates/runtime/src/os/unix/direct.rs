//! What `os` hands to the system almost as it is. Most programs need nothing of this.

use super::processes::{addresses, execve};
use super::records::LARGEST;
use super::{MOST_AT_ONCE, Path, fail_with, last_error};
use crate::late::late;
use alloc::{ffi::CString, vec, vec::Vec};
use core::ffi::{CStr, c_char, c_int, c_long, c_uint, c_void};
use core::ptr;

/// The number of a device.
#[cfg(target_os = "macos")]
type Device = i32;
#[cfg(target_os = "linux")]
type Device = u64;

unsafe extern "C" {
    // The usual one leaves out all groups after the sixteenth.
    #[cfg_attr(target_os = "macos", link_name = "getgroups$DARWIN_EXTSN")]
    fn getgroups(count: c_int, groups: *mut c_uint) -> c_int;
}

late! {
    safe fn chroot(path: Path) -> c_int;
    safe fn fchdir(file: c_int) -> c_int;
    // The mode is a `u16` in some systems, which makes no difference here.
    safe fn fchmod(file: c_int, mode: c_int) -> c_int;
    safe fn fchown(file: c_int, user: c_uint, group: c_uint) -> c_int;
    safe fn getpriority(which: c_int, who: c_uint) -> c_int;
    safe fn setpriority(which: c_int, who: c_uint, priority: c_int) -> c_int;
    safe fn lockf(file: c_int, what: c_int, size: i64) -> c_int;
    safe fn mknod(path: Path, mode: c_int, device: Device) -> c_int;
    safe fn pathconf(path: Path, name: c_int) -> c_long;
    safe fn fpathconf(file: c_int, name: c_int) -> c_long;
    safe fn sysconf(name: c_int) -> c_long;
    safe fn setuid(user: c_uint) -> c_int;
    safe fn setgid(group: c_uint) -> c_int;
    safe fn seteuid(user: c_uint) -> c_int;
    safe fn setegid(group: c_uint) -> c_int;
    safe fn setreuid(user: c_uint, effective: c_uint) -> c_int;
    safe fn setregid(group: c_uint, effective: c_uint) -> c_int;
    safe fn sync();
    safe fn sched_yield() -> c_int;
    safe fn sched_get_priority_max(policy: c_int) -> c_int;
    safe fn sched_get_priority_min(policy: c_int) -> c_int;
    safe fn tcgetpgrp(file: c_int) -> c_int;
    safe fn tcsetpgrp(file: c_int, group: c_int) -> c_int;
    safe fn initgroups(user: Path, group: c_int) -> c_int;
    #[cfg(target_os = "macos")]
    safe fn chflags(path: Path, flags: c_uint) -> c_int;
    #[cfg(target_os = "macos")]
    safe fn lchflags(path: Path, flags: c_uint) -> c_int;
    #[cfg(target_os = "macos")]
    safe fn lchmod(path: Path, mode: c_int) -> c_int;
    #[cfg(target_os = "macos")]
    safe fn sendfile(
        from: c_int,
        to: c_int,
        offset: i64,
        size: &mut i64,
        around: Option<&c_void>,
        flags: c_int,
    ) -> c_int;
    #[cfg(target_os = "linux")]
    safe fn sendfile(to: c_int, from: c_int, offset: &mut i64, size: usize) -> isize;
}

late! {
    #[cfg(target_os = "linux")]
    fn sched_getaffinity(process: c_int, size: usize, set: *mut c_void) -> c_int;
    #[cfg(target_os = "linux")]
    fn sched_setaffinity(process: c_int, size: usize, set: *const c_void) -> c_int;
    fn pread(file: c_int, bytes: *mut c_void, size: usize, offset: i64) -> isize;
    fn pwrite(file: c_int, bytes: *const c_void, size: usize, offset: i64) -> isize;
    fn setgroups(count: c_int, groups: *const c_uint) -> c_int;
    fn getgrouplist(user: Path, group: c_int, groups: *mut c_uint, count: &mut c_int) -> c_int;
    fn confstr(name: c_int, to: *mut c_char, size: usize) -> usize;
    fn getloadavg(to: *mut f64, count: c_int) -> c_int;
    fn times(record: *mut c_void) -> c_long;
    fn statvfs(path: Path, record: *mut c_void) -> c_int;
    fn fstatvfs(file: c_int, record: *mut c_void) -> c_int;
    fn wait4(process: c_int, status: *mut c_int, options: c_int, record: *mut c_void) -> c_int;
    fn waitid(kind: c_int, process: c_uint, record: *mut c_void, options: c_int) -> c_int;
}

/// Something with a path or a name, some bytes and up to four numbers. Returns less than 0 after a
/// failure, and sometimes also without one. Then there is no number for why it failed.
pub fn act(what: i64, text: &CStr, data: &[u8], numbers: [i64; 4]) -> i64 {
    let [a, b, c, _] = numbers.map(|number| number as c_int);
    let path: Path = text.into();
    fail_with(0);
    let result = match what {
        0 => chroot(path),
        1 => fchdir(a),
        2 => fchmod(a, b),
        3 => fchown(a, b as c_uint, c as c_uint),
        4 => getpriority(a, b as c_uint),
        5 => setpriority(a, b as c_uint, c),
        6 => lockf(a, b, numbers[2]),
        7 => mknod(path, a, numbers[1] as Device),
        8 => return pathconf(path, a),
        9 => return fpathconf(a, b),
        10 => return sysconf(a),
        11 => setuid(a as c_uint),
        12 => setgid(a as c_uint),
        13 => seteuid(a as c_uint),
        14 => setegid(a as c_uint),
        15 => setreuid(a as c_uint, b as c_uint),
        16 => setregid(a as c_uint, b as c_uint),
        17 => {
            sync();
            0
        }
        18 => sched_yield(),
        19 => sched_get_priority_max(a),
        20 => sched_get_priority_min(a),
        21 => tcgetpgrp(a),
        22 => tcsetpgrp(a, b),
        23 => initgroups(path, a),
        24 => return send(numbers),
        // SAFETY: there are at least so many bytes behind the pointer.
        25 => return unsafe { pwrite(a, data.as_ptr().cast(), data.len().min(MOST_AT_ONCE), numbers[1]) as i64 },
        // SAFETY: the data has this many numbers of groups, and the system copies them from there.
        26 => unsafe { setgroups((data.len() / 4) as c_int, data.as_ptr().cast()) },
        #[cfg(target_os = "macos")]
        27 => chflags(path, a as c_uint),
        #[cfg(target_os = "macos")]
        28 => lchflags(path, a as c_uint),
        #[cfg(target_os = "macos")]
        29 => lchmod(path, a),
        // SAFETY: the pointer and the size describe the bytes.
        #[cfg(target_os = "linux")]
        30 => unsafe { sched_setaffinity(a, data.len(), data.as_ptr().cast()) },
        _ => -1,
    };
    result.into()
}

/// Sends a part of a file to another one. Returns how many bytes that were.
#[cfg(target_os = "macos")]
fn send([to, from, offset, mut size]: [i64; 4]) -> i64 {
    let result = sendfile(from as c_int, to as c_int, offset, &mut size, None, 0);
    // It can fail after a few bytes, which are gone.
    if result < 0 && size == 0 { -1 } else { size }
}

#[cfg(target_os = "linux")]
fn send([to, from, mut offset, size]: [i64; 4]) -> i64 {
    sendfile(to as c_int, from as c_int, &mut offset, size as usize) as i64
}

/// Asks for a record or a text, and returns its bytes, or `None` after a failure.
pub fn ask(what: i64, text: &CStr, [a, b, c]: [i64; 3]) -> Option<Vec<u8>> {
    let (first, second) = (a as c_int, b as c_int);
    fail_with(0);
    let mut room = vec![0u64; LARGEST / 8];
    let size = size_of_val(&room[..]);
    let record = room.as_mut_ptr().cast::<c_void>();
    // SAFETY: there is room for the largest of these records.
    let result: i64 = unsafe {
        match what {
            0 => return name_of(first),
            1 => return groups(|count, all| getgroups(*count, all)),
            2 => return groups(|count, all| getgrouplist(text.into(), first, all, count)),
            3 => getloadavg(record.cast(), 3).into(),
            4 => {
                let elapsed = times(record);
                record.cast::<i64>().add(4).write(elapsed);
                0
            }
            5 => statvfs(text.into(), record).into(),
            6 => fstatvfs(first, record).into(),
            7 => {
                let mut status = 0;
                let process = wait4(first, &raw mut status, second, record.cast::<u8>().add(8).cast());
                record.cast::<[c_int; 2]>().write([process, status]);
                process.into()
            }
            8 => waitid(first, b as c_uint, record, c as c_int).into(),
            9 => return read_at(first, b as usize, c),
            #[cfg(target_os = "linux")]
            10 => sched_getaffinity(first, size, record).into(),
            _ => -1,
        }
    };
    // SAFETY: the pointer and the size describe the room, and all of it has a value.
    (result >= 0).then(|| unsafe { core::slice::from_raw_parts(record.cast::<u8>(), size) }.to_vec())
}

/// What the system says for the number of a name. The result is empty if it says nothing.
fn name_of(name: c_int) -> Option<Vec<u8>> {
    // SAFETY: nothing is written if there is no room.
    let size = unsafe { confstr(name, ptr::null_mut(), 0) };
    let mut to = vec![0; size];
    if size == 0 {
        return (last_error() == 0).then_some(to);
    }
    // SAFETY: the pointer and the size describe `to`.
    unsafe { confstr(name, to.as_mut_ptr().cast(), size) };
    to.pop();
    Some(to)
}

/// The numbers of groups, with four bytes for each. The function gets how many there is room for,
/// and returns how many there are, or says it in the number that it gets.
fn groups(find: impl Fn(&mut c_int, *mut c_uint) -> c_int) -> Option<Vec<u8>> {
    const MOST: c_int = 1 << 16;
    let (mut all, mut count) = (vec![0u32; MOST as usize], MOST);
    let found = find(&mut count, all.as_mut_ptr());
    if found < 0 {
        return None;
    }
    let count = if count < MOST { count } else { found };
    Some(all[..count as usize].iter().flat_map(|group| group.to_le_bytes()).collect())
}

fn read_at(file: c_int, size: usize, offset: i64) -> Option<Vec<u8>> {
    let mut to = vec![0; size.min(1 << 30)];
    // SAFETY: the pointer and the size describe `to`.
    let count = unsafe { pread(file, to.as_mut_ptr().cast(), to.len(), offset) };
    to.truncate(usize::try_from(count).ok()?);
    Some(to)
}

/// Turns this process into another program, which is at the first of these paths where there is one.
/// Returns why that failed.
pub fn become_program(paths: &[CString], arguments: &[CString], environment: &[CString]) -> c_int {
    let (arguments, environment) = (addresses(arguments), addresses(environment));
    let mut reason = 0;
    for path in paths {
        // SAFETY: both lists end with a null pointer, and their texts with a zero.
        unsafe { execve(path.as_c_str().into(), arguments.as_ptr(), environment.as_ptr()) };
        if reason == 0 || matches!(reason, super::NOT_FOUND | super::NO_FOLDER) {
            reason = last_error();
        }
    }
    reason
}
