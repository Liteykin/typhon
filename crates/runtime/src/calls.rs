//! System calls for the library, which decides itself what a failure means.
//!
//! A call that fails returns less than 0 or something empty, and [`last_failure`] says why.

use crate::lists::List;
use crate::objects::Ref;
use crate::os::signals::{until_signal, wait_until_signal};
use crate::os::{self, direct, events, logs, processes, signals};
use crate::text::{self, Text};
use crate::{Context, bytes};
use alloc::{ffi::CString, format, string::String, vec, vec::Vec};
use core::ffi::c_int;
use core::sync::atomic::{AtomicI32, Ordering::Relaxed};

/// Why the last call failed.
static FAILURE: AtomicI32 = AtomicI32::new(0);

/// Keeps the reason if a call failed.
pub fn noted(result: i64) -> i64 {
    if result < 0 {
        FAILURE.store(os::last_error(), Relaxed);
    }
    result
}

/// A text of the system, or an empty one if there is none, which is a failure.
pub fn noted_text(text: Option<String>) -> String {
    text.unwrap_or_else(|| {
        noted(-1);
        String::new()
    })
}

pub fn clear_failure() {
    FAILURE.store(0, Relaxed);
}

/// The number for why the last call failed.
pub fn last_failure(_: &mut Context) -> i64 {
    FAILURE.load(Relaxed).into()
}

/// The number that says that something would have to wait.
pub fn busy_number(_: &mut Context) -> i64 {
    processes::BUSY.into()
}

/// Two numbers of files, or a process and its status, as one number.
fn both(low: c_int, high: c_int) -> i64 {
    i64::from(low as u32) | i64::from(high) << 32
}

/// A call that takes only numbers.
pub fn call(_: &mut Context, what: i64, a: i64, b: i64) -> i64 {
    let (first, second) = (a as c_int, b as c_int);
    let call = || {
        let result = match what {
            0 => os::close(first).into(),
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
            17 => processes::ftruncate(first, b).into(),
            18 => os::change_priority(first).into(),
            19 => os::is_terminal(first).into(),
            20 => processes::flags(first, second).into(),
            21 => processes::setpgid(first, second).into(),
            22 => processes::fork().into(),
            23 => os::setting(first),
            24 => processes::set_flags(first, second).into(),
            25 => os::clock(first, second != 0),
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
            38 => os::set_clock(first, b),
            _ => -1,
        };
        result as isize
    };
    // Those that wait for a process, a device or a signal.
    let result = if matches!(what, 6 | 16 | 27 | 30 | 35) { wait_until_signal(call) } else { until_signal(call) };
    noted(result as i64)
}

/// Moves the place in a file. Returns the new one.
pub fn seek(_: &mut Context, file: i64, offset: i64, whence: i64) -> i64 {
    noted(os::lseek(file as c_int, offset, whence as c_int))
}

/// Opens a file for its number.
pub fn open(_: &mut Context, path: Text, flags: i64, mode: i64) -> i64 {
    let Ok(path) = CString::new(path.str()) else { return -1 };
    let flags = flags as c_int | os::CLOSE_ON_EXEC;
    noted(wait_until_signal(|| os::open_once(&path, flags, mode as c_int)) as i64)
}

/// Reads once, at most this many bytes.
pub fn read(cx: &mut Context, file: i64, size: i64) -> Ref {
    let mut data = vec![0; size.clamp(0, 1 << 30) as usize];
    let count = wait_until_signal(|| os::read_once(file as c_int, &mut data));
    clear_failure();
    noted(count as i64);
    let data = &data[..count.max(0) as usize];
    bytes::new(cx, data.len(), |all| all.copy_from_slice(data))
}

/// Writes once, from a place in the data on. Returns the number of bytes.
pub fn write(cx: &mut Context, file: i64, data: List, start: i64) -> i64 {
    let data = data.bytes(cx).get(start as usize..).unwrap_or_default();
    noted(wait_until_signal(|| os::write_once(file as c_int, data)) as i64)
}

/// Waits until something can be done with one of these files. The text has a number for each and
/// one for what to wait for, and the result has what can be done with each.
pub fn wait_for(cx: &mut Context, files: Text, milliseconds: i64) -> Ref {
    let numbers: Vec<i32> = files.str().split_whitespace().filter_map(|number| number.parse().ok()).collect();
    let answers = events::poll(numbers.as_chunks().0, milliseconds);
    clear_failure();
    let Some(answers) = answers else {
        noted(-1);
        return text::empty();
    };
    let answers: Vec<String> = answers.iter().map(|answer| format!("{answer}")).collect();
    text::new(cx, &[&answers.join(" ")])
}

/// Something that the system can say: what a failure or a signal means, who has logged in, what the
/// system is, or where a terminal is.
pub fn say(cx: &mut Context, what: i64, number: i64) -> Ref {
    let number = number as c_int;
    let found = match what {
        0 => os::explain(number),
        1 => noted_text(processes::name_of_signal(number)),
        2 => noted_text(processes::login()),
        3 => noted_text(processes::terminal(number)),
        5 => noted_text(processes::other_terminal(number)),
        _ => processes::about_system().join("\0"),
    };
    text::new(cx, &[&found])
}

fn texts(text: &str) -> Vec<CString> {
    text.split('\0').filter_map(|part| CString::new(part).ok()).collect()
}

/// The variables for another program, which start with `=` if they aren't those of this one.
fn environment_of(own: Text) -> Vec<CString> {
    match own.str().strip_prefix('=') {
        Some("") => vec![],
        Some(own) => texts(own),
        None => os::variables().into_iter().filter_map(|variable| CString::new(variable).ok()).collect(),
    }
}

/// Starts a program. `paths` says where it may be, and an empty `folder` is the one of this
/// program. `environment` starts with `=` if there is one. The numbers are the files for its input,
/// output and errors, whether it only gets those, whether it starts a session, the group of
/// processes or -1, the mode for files or -1, and whether signals act as usual.
///
/// Returns the number of the process, -1 if it can't be started, or -2 if there is no such folder.
pub fn start(_: &mut Context, paths: Text, arguments: Text, folder: Text, environment: Text, numbers: Text) -> i64 {
    let mut wanted = [0; 8];
    wanted.iter_mut().zip(numbers.str().split(' ')).for_each(|(to, part)| *to = part.parse().unwrap_or(-1));
    let program = processes::Program {
        paths: texts(paths.str()),
        arguments: texts(arguments.str()),
        folder: CString::new(folder.str()).unwrap_or_default(),
        environment: environment_of(environment),
        wanted,
    };
    match program.start() {
        Ok(process) => noted(process.into()),
        Err([how, why]) => {
            FAILURE.store(why, Relaxed);
            how.into()
        }
    }
}

/// Something for `os` that says how it went with a number.
#[expect(clippy::too_many_arguments)]
pub fn act(cx: &mut Context, what: i64, text: Text, data: List, a: i64, b: i64, c: i64, d: i64) -> i64 {
    // The library has refused any other text.
    let text = CString::new(text.str()).unwrap_or_default();
    noted(direct::act(what, &text, data.bytes(cx), [a, b, c, d]))
}

/// The bytes of something that `os` asks for. They are empty after a failure, and sometimes also
/// without one.
pub fn ask(cx: &mut Context, what: i64, text: Text, a: i64, b: i64, c: i64) -> Ref {
    let text = CString::new(text.str()).unwrap_or_default();
    let found = direct::ask(what, &text, [a, b, c]);
    clear_failure();
    let all = found.unwrap_or_else(|| {
        noted(-1);
        vec![]
    });
    bytes::new(cx, all.len(), |to| to.copy_from_slice(&all))
}

/// Turns the process into another program, as [`start`] says it. Returns why that failed.
pub fn replace(_: &mut Context, paths: Text, arguments: Text, environment: Text) -> i64 {
    // The new program ignores them too, as in Python.
    signals::ignore_broken_pipes(true);
    let environment = environment_of(environment);
    direct::become_program(&texts(paths.str()), &texts(arguments.str()), &environment).into()
}

/// Ends the program without doing anything else.
pub fn leave(_: &mut Context, code: i64) {
    os::leave(code as u8)
}

/// The log of the system: starts to use it, writes to it, stops, or sets which messages it takes.
pub fn log(_: &mut Context, what: i64, first: i64, second: i64, text: Text) -> i64 {
    let (first, second) = (first as c_int, second as c_int);
    // The library has refused any other text.
    let text = CString::new(text.str()).unwrap_or_default();
    match what {
        0 => logs::open(text, first, second),
        1 => logs::write(first, &text),
        2 => logs::closelog(),
        _ => return logs::setlogmask(first).into(),
    }
    0
}
