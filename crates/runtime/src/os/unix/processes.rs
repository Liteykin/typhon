//! Processes, and what they have: files, groups, a user and a terminal.

use super::signals::ignore_broken_pipes;
use super::{NO_FOLDER, NOT_FOUND, Path, again, chdir, close, last_error, leave, read, sysconf, text_at, write_once};
use alloc::{ffi::CString, string::String, vec::Vec};
use core::ffi::{CStr, c_char, c_int, c_uint};
use core::ptr;

#[cfg(target_os = "macos")]
mod system {
    /// `fcntl` that makes another number for a file, which no other program gets.
    pub const DUPLICATE: i32 = 67;
    /// The size of each part of what `uname` says.
    pub const PART: usize = 256;
    pub const BUSY: i32 = 35;
    /// `sysconf` for the number of files that a process can have.
    pub const MOST_FILES: i32 = 5;
}

#[cfg(target_os = "linux")]
mod system {
    pub const DUPLICATE: i32 = 1030;
    pub const PART: usize = 65;
    pub const BUSY: i32 = 11;
    pub const MOST_FILES: i32 = 4;
}

pub use system::BUSY;

const SET_FLAGS: c_int = 2;
const CLOSE_ON_EXEC: c_int = 1;

unsafe extern "C" {
    pub safe fn dup2(file: c_int, new: c_int) -> c_int;
    pub safe fn kill(process: c_int, signal: c_int) -> c_int;
    pub safe fn killpg(group: c_int, signal: c_int) -> c_int;
    pub safe fn getuid() -> c_uint;
    pub safe fn geteuid() -> c_uint;
    pub safe fn getgid() -> c_uint;
    pub safe fn getegid() -> c_uint;
    pub safe fn getppid() -> c_int;
    pub safe fn getpgid(process: c_int) -> c_int;
    pub safe fn setpgid(process: c_int, group: c_int) -> c_int;
    pub safe fn getsid(process: c_int) -> c_int;
    pub safe fn setsid() -> c_int;
    pub safe fn umask(mode: c_int) -> c_int;
    pub safe fn fsync(file: c_int) -> c_int;
    pub safe fn ftruncate(file: c_int, size: i64) -> c_int;
    pub safe fn nice(more: c_int) -> c_int;
    pub safe fn tcsendbreak(file: c_int, duration: c_int) -> c_int;
    pub safe fn tcdrain(file: c_int) -> c_int;
    pub safe fn tcflush(file: c_int, queue: c_int) -> c_int;
    pub safe fn tcflow(file: c_int, action: c_int) -> c_int;
    pub safe fn flock(file: c_int, operation: c_int) -> c_int;
    pub safe fn posix_openpt(flags: c_int) -> c_int;
    pub safe fn grantpt(file: c_int) -> c_int;
    pub safe fn unlockpt(file: c_int) -> c_int;
    pub safe fn pause() -> c_int;
    pub safe fn raise(signal: c_int) -> c_int;
    pub safe fn pthread_self() -> usize;
    pub safe fn alarm(seconds: c_uint) -> c_uint;
    // A program has one thread, which goes on in both processes.
    pub safe fn fork() -> c_int;

    safe fn pipe(files: &mut [c_int; 2]) -> c_int;
    fn fcntl(file: c_int, what: c_int, ...) -> c_int;
    safe fn waitpid(process: c_int, status: Option<&mut c_int>, options: c_int) -> c_int;
    pub fn execve(path: Path, arguments: *const *const c_char, environment: *const *const c_char) -> c_int;
    safe fn uname(parts: &mut [u8; 6 * system::PART]) -> c_int;
    safe fn getlogin() -> *const c_char;
    safe fn ttyname(file: c_int) -> *const c_char;
    safe fn ptsname(file: c_int) -> *const c_char;
    safe fn strsignal(number: c_int) -> *const c_char;
}

/// Another number for a file, which is at least `least`. Programs that this one starts don't get
/// it.
pub fn duplicate(file: c_int, least: c_int) -> c_int {
    // SAFETY: this takes a number.
    unsafe { fcntl(file, system::DUPLICATE, least) }
}

/// The flags of a file that `what` asks for.
pub fn flags(file: c_int, what: c_int) -> c_int {
    // SAFETY: the library only passes numbers here that need nothing else.
    unsafe { fcntl(file, what) }
}

/// Sets whether other programs get a file.
pub fn set_flags(file: c_int, flags: c_int) -> c_int {
    // SAFETY: this takes a number.
    unsafe { fcntl(file, SET_FLAGS, flags) }
}

/// Makes a pipe that other programs don't get. Whoever writes to one that nobody reads gets a
/// failure and no signal.
pub fn new_pipe() -> Option<[c_int; 2]> {
    let mut files = [0; 2];
    ignore_broken_pipes(true);
    if pipe(&mut files) < 0 {
        return None;
    }
    files.iter().for_each(|&file| _ = set_flags(file, CLOSE_ON_EXEC));
    Some(files)
}

/// Waits for a process. Returns its number and its status.
pub fn wait(process: c_int, options: c_int) -> Option<(c_int, c_int)> {
    let mut status = 0;
    let process = waitpid(process, Some(&mut status), options);
    (process >= 0).then_some((process, status))
}

pub fn name_of_signal(number: c_int) -> Option<String> {
    // SAFETY: the text stays until the next call.
    unsafe { text_at(strsignal(number)) }
}

/// The name of the user who has logged in.
pub fn login() -> Option<String> {
    // SAFETY: the text stays until the next call.
    unsafe { text_at(getlogin()) }
}

/// The path of a terminal.
pub fn terminal(file: c_int) -> Option<String> {
    // SAFETY: the text stays until the next call.
    unsafe { text_at(ttyname(file)) }
}

/// The path of the other side of a terminal that a program made.
pub fn other_terminal(file: c_int) -> Option<String> {
    // SAFETY: the text stays until the next call.
    unsafe { text_at(ptsname(file)) }
}

/// The name of the system, the name of the computer, the release, the version and the hardware.
pub fn about_system() -> [String; 5] {
    let mut parts = [0u8; 6 * system::PART];
    uname(&mut parts);
    [0, 1, 2, 3, 4].map(|index| {
        let part = CStr::from_bytes_until_nul(&parts[index * system::PART..]).unwrap_or_default();
        part.to_string_lossy().into_owned()
    })
}

/// A program to start.
pub struct Program {
    /// Where it may be.
    pub paths: Vec<CString>,
    pub arguments: Vec<CString>,
    /// Where it starts, or an empty text for the folder of this program.
    pub folder: CString,
    pub environment: Vec<CString>,
    /// The files for its input, output and errors, whether it only gets those, whether it starts a
    /// session, the group of processes or -1, the mode for files or -1, and whether signals act as
    /// usual.
    pub wanted: [c_int; 8],
}

/// The addresses of some texts, with a null pointer after the last one.
pub fn addresses(all: &[CString]) -> Vec<*const c_char> {
    all.iter().map(|text| text.as_ptr()).chain([ptr::null()]).collect()
}

impl Program {
    /// Returns the number of the process. If it can't start, the first number is -1, or -2 for a
    /// folder that isn't there, and the second one says why.
    pub fn start(&self) -> Result<c_int, [c_int; 2]> {
        // It says why the program can't start. Otherwise it closes when the program starts.
        let Some([reads, writes]) = new_pipe() else { return Err([-1, last_error()]) };
        let (arguments, environment) = (addresses(&self.arguments), addresses(&self.environment));
        let process = fork();
        if process == 0 {
            // The new process only makes system calls until it is another program.
            let answer = self.become_program(&arguments, &environment, writes);
            let [how, why] = answer.map(c_int::to_ne_bytes);
            write_once(writes, &[how, why].concat());
            leave(255);
        }
        let failure = last_error();
        close(writes);
        let mut answer = [0 as c_int; 2];
        let count = match process {
            ..0 => 0,
            // SAFETY: the pointer and the size describe `answer`.
            _ => again(|| unsafe { read(reads, answer.as_mut_ptr().cast(), size_of_val(&answer)) }),
        };
        close(reads);
        if process < 0 {
            return Err([-1, failure]);
        }
        if count <= 0 {
            return Ok(process);
        }
        again(|| waitpid(process, None, 0) as isize);
        Err(answer)
    }

    /// Turns a new process into this program. Returns only if that fails: how, and why.
    fn become_program(
        &self,
        arguments: &[*const c_char],
        environment: &[*const c_char],
        mut answers: c_int,
    ) -> [c_int; 2] {
        let [input, output, errors, only_those, is_session, group, mode, usual_signals] = self.wanted;
        let failed = |how: c_int| [how, last_error()];
        // None of the numbers that it needs may be one of the first three.
        let away = |file: c_int| if (0..3).contains(&file) { duplicate(file, 3) } else { file };
        // A file that stays where it is needs nothing but that the program gets it.
        let mut moved = [input, output, errors];
        for (place, file) in moved.iter_mut().enumerate() {
            if *file != place as c_int {
                *file = away(*file);
            }
        }
        answers = away(answers);
        set_flags(answers, CLOSE_ON_EXEC);
        for (place, &file) in moved.iter().enumerate() {
            let place = place as c_int;
            if file == place {
                set_flags(place, 0);
            } else if file >= 0 && dup2(file, place) < 0 {
                return failed(-1);
            }
        }
        if !self.folder.is_empty() && chdir(self.folder.as_c_str().into()) < 0 {
            return failed(-2);
        }
        if mode >= 0 {
            umask(mode);
        }
        if usual_signals > 0 {
            ignore_broken_pipes(false);
        }
        if is_session > 0 {
            setsid();
        }
        if group >= 0 && setpgid(0, group) < 0 {
            return failed(-1);
        }
        if only_those > 0 {
            let most = sysconf(system::MOST_FILES).clamp(256, 1 << 16) as c_int;
            (3..most).filter(|&file| file != answers).for_each(|file| _ = close(file));
        }
        let mut reason = 0;
        for path in &self.paths {
            // SAFETY: both lists end with a null pointer, and their texts with a zero.
            unsafe { execve(path.as_c_str().into(), arguments.as_ptr(), environment.as_ptr()) };
            let failure = last_error();
            if reason == 0 && !matches!(failure, NOT_FOUND | NO_FOLDER) {
                reason = failure;
            }
        }
        [-1, if reason == 0 { last_error() } else { reason }]
    }
}
