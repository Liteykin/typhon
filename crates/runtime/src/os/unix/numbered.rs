//! The calls that take only numbers. The library knows what each of these numbers means.

use super::processes;
use alloc::string::String;
use core::ffi::c_int;

/// Two numbers of files, or a process and its status, as one number.
fn both(low: c_int, high: c_int) -> i64 {
    i64::from(low as u32) | i64::from(high) << 32
}

/// Whether a call waits for a process, a device or a signal.
pub fn waits(what: i64) -> bool {
    matches!(what, 6 | 16 | 27 | 30 | 35)
}

pub fn call(what: i64, a: i64, b: i64) -> i64 {
    let (first, second) = (a as c_int, b as c_int);
    match what {
        0 => super::close(first).into(),
        1 => processes::duplicate(first, 0).into(),
        2 => processes::dup2(first, second).into(),
        3 => processes::new_pipe().map_or(-1, |[reads, writes]| both(reads, writes)),
        4 => processes::kill(first, second).into(),
        5 => processes::killpg(first, second).into(),
        6 => processes::wait(first, second).map_or(-1, |(process, status)| both(status, process)),
        7 => processes::getuid().into(),
        8 => processes::geteuid().into(),
        9 => processes::getgid().into(),
        10 => processes::getegid().into(),
        11 => processes::getppid().into(),
        12 => processes::getpgid(first).into(),
        13 => processes::getsid(first).into(),
        14 => processes::setsid().into(),
        15 => processes::umask(first).into(),
        16 => processes::fsync(first).into(),
        17 => super::cut(first, b).into(),
        18 => super::change_priority(first).into(),
        19 => super::is_terminal(first).into(),
        20 => processes::flags(first, second).into(),
        21 => processes::setpgid(first, second).into(),
        22 => processes::fork().into(),
        23 => super::setting(first),
        24 => processes::set_flags(first, second).into(),
        25 => super::clock(first, second != 0),
        26 => processes::tcsendbreak(first, second).into(),
        27 => processes::tcdrain(first).into(),
        28 => processes::tcflush(first, second).into(),
        29 => processes::tcflow(first, second).into(),
        30 => processes::flock(first, second).into(),
        31 => processes::alarm(first as u32).into(),
        32 => processes::posix_openpt(first).into(),
        33 => processes::grantpt(first).into(),
        34 => processes::unlockpt(first).into(),
        35 => processes::pause().into(),
        36 => processes::raise(first).into(),
        37 => processes::pthread_self() as i64,
        38 => super::set_clock(first, b),
        _ => -1,
    }
}

/// What a failure or a signal means, who has logged in, where a terminal is, or what the system is.
pub fn say(what: i64, number: c_int) -> Option<String> {
    match what {
        0 => Some(super::explain(number)),
        1 => processes::name_of_signal(number),
        2 => processes::login(),
        3 => processes::terminal(number),
        5 => processes::other_terminal(number),
        _ => Some(processes::about_system().join("\0")),
    }
}
