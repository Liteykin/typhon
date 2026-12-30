//! Starts other programs, and waits for them.

use super::*;

const INPUT: u32 = 0;
const FOREVER: u32 = u32::MAX;

/// How a program starts.
#[repr(C)]
struct Startup {
    size: u32,
    unused: [usize; 3],
    /// Where its window is, and how it looks.
    window: [u32; 7],
    flags: u32,
    show: u16,
    more_size: u16,
    more: usize,
    /// Its input, its output and its errors.
    files: [Handle; 3],
    attributes: *mut u64,
}

#[derive(Default)]
#[repr(C)]
struct Started {
    process: usize,
    thread: usize,
    numbers: [u32; 2],
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    safe fn GetStdHandle(which: u32) -> Handle;
    safe fn GetProcessId(process: Handle) -> u32;
    safe fn GetExitCodeProcess(process: Handle, code: &mut u32) -> c_int;
    safe fn TerminateProcess(process: Handle, code: u32) -> c_int;
    safe fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn CreatePipe(reads: &mut Handle, writes: &mut Handle, security: *const c_void, size: u32) -> c_int;
    safe fn DuplicateHandle(
        from: Handle,
        file: Handle,
        to: Handle,
        new: &mut Handle,
        access: u32,
        is_inherited: c_int,
        how: u32,
    ) -> c_int;
    fn InitializeProcThreadAttributeList(list: *mut u64, count: u32, flags: u32, size: &mut usize) -> c_int;
    fn UpdateProcThreadAttribute(
        list: *mut u64,
        flags: u32,
        what: usize,
        value: *const Handle,
        size: usize,
        old: *mut c_void,
        old_size: *mut usize,
    ) -> c_int;
    fn DeleteProcThreadAttributeList(list: *mut u64);
    fn CreateProcessW(
        program: Option<Start>,
        command: *mut u16,
        process_security: *const c_void,
        thread_security: *const c_void,
        inherits: c_int,
        flags: u32,
        environment: Option<Start>,
        folder: Option<Start>,
        startup: &Startup,
        started: &mut Started,
    ) -> c_int;
}

/// A file for a program that this one starts: one of the C library, or the one that this program
/// has in the same place if the number is negative.
fn file_for(place: u32, number: i64) -> Option<Open> {
    const SAME_ACCESS: u32 = 2;
    let mut own = None;
    let file = if number >= 0 {
        handle_of(number as c_int).or_else(|| {
            fail_with(BAD_FILE);
            None
        })?
    } else {
        // The system counts down from -10.
        let file = GetStdHandle((-10 - place.cast_signed()).cast_unsigned());
        if file.is_null() || file == NO_HANDLE {
            let (mut reads, mut writes) = (null_mut(), null_mut());
            // SAFETY: the pipe gets the usual security.
            if unsafe { CreatePipe(&mut reads, &mut writes, null(), 0) } == 0 {
                failed();
                return None;
            }
            // Nobody has the other end, so that there is nothing to read, and nowhere to write.
            let (kept, _) = if place == INPUT { (Open(reads), Open(writes)) } else { (Open(writes), Open(reads)) };
            own.insert(kept).0
        } else {
            file
        }
    };
    let (here, mut new) = (GetCurrentProcess(), null_mut());
    if DuplicateHandle(here, file, here, &mut new, 0, 1, SAME_ACCESS) == 0 {
        failed();
        return None;
    }
    Some(Open(new))
}

/// The list that says which files a program gets.
struct Listed<'a>(Vec<u64>, #[expect(dead_code, reason = "the system reads it later")] &'a [Handle]);

impl<'a> Listed<'a> {
    fn new(files: &'a [Handle]) -> Option<Listed<'a>> {
        const FILES: usize = 0x2_0002;
        let mut size = 0;
        // SAFETY: without a list, this only says how large it has to be.
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut size) };
        let mut list = vec![0; size.div_ceil(size_of::<u64>())];
        let start = list.as_mut_ptr();
        // SAFETY: the list is large enough.
        if unsafe { InitializeProcThreadAttributeList(start, 1, 0, &mut size) } == 0 {
            failed();
            return None;
        }
        let list = Listed(list, files);
        let size = size_of_val(files);
        // SAFETY: the pointer and the size describe the files, which live longer than the list.
        let is_there =
            unsafe { UpdateProcThreadAttribute(start, 0, FILES, files.as_ptr(), size, null_mut(), null_mut()) };
        (by_system(is_there) == 0).then_some(list)
    }
}

impl Drop for Listed<'_> {
    fn drop(&mut self) {
        // SAFETY: the system has made this list.
        unsafe { DeleteProcThreadAttributeList(self.0.as_mut_ptr()) };
    }
}

/// Starts a program. Without a `program`, the system looks for the first word of `command`. Without
/// a `folder`, it starts in the folder of this one. The environment has a zero after each variable.
/// The numbers are the files for its input, its output and its errors, whether it only gets those,
/// the flags for how it is made, those for how it starts, and how it shows its window.
///
/// Returns a handle, or a negative number after a failure.
pub fn start(program: &str, command: &str, folder: Option<&str>, environment: Option<&str>, numbers: &[i64]) -> i64 {
    const HAS_FILES: u32 = 0x100;
    const HAS_WIDE_ENVIRONMENT: u32 = 0x400;
    const HAS_ATTRIBUTES: u32 = 0x8_0000;
    const CHARACTERS: u32 = 2;
    let &[input, output, errors, only_those, made, how, show] = numbers else {
        unreachable!("the library gives all of them")
    };
    let mut startup = Startup {
        size: size_of::<Startup>() as u32,
        unused: [0; 3],
        window: [0; 7],
        flags: how as u32,
        show: show as u16,
        more_size: 0,
        more: 0,
        files: [null_mut(); 3],
        attributes: null_mut(),
    };
    let numbers = [input, output, errors];
    let mut files = vec![];
    if numbers.iter().any(|&number| number >= 0) {
        for (place, number) in (0..).zip(numbers) {
            let Some(file) = file_for(place, number) else { return -1 };
            startup.files[place as usize] = file.0;
            files.push(file);
        }
        startup.flags |= HAS_FILES;
    }
    // The system refuses some handles of consoles in a list, and gives them to the program anyway.
    let is_special = |file: Handle| file.addr() & 3 == 3 && GetFileType(file) == CHARACTERS;
    let given: Vec<Handle> = files.iter().map(|file| file.0).filter(|&file| !is_special(file)).collect();
    let mut listed = None;
    if only_those > 0 && !given.is_empty() {
        listed = Listed::new(&given);
        let Some(list) = &mut listed else { return -1 };
        startup.attributes = list.0.as_mut_ptr();
    }
    let program = (!program.is_empty()).then(|| Path::from(program));
    let (mut command, folder) = (Path::from(command), folder.map(Path::from));
    let environment = environment.map(|all| Path(all.encode_utf16().chain([0, 0]).collect()));
    let mut started = Started::default();
    // SAFETY: `command` ends with a zero, the environment with two, and the system changes nothing but
    // `command` and `started`.
    let is_started = unsafe {
        CreateProcessW(
            program.as_ref().map(Path::start),
            command.0.as_mut_ptr(),
            null(),
            null(),
            (only_those == 0 || listed.is_some()).into(),
            made as u32 | HAS_WIDE_ENVIRONMENT | HAS_ATTRIBUTES,
            environment.as_ref().map(Path::start),
            folder.as_ref().map(Path::start),
            &startup,
            &mut started,
        )
    };
    if by_system(is_started) < 0 {
        return -1;
    }
    drop(Open(started.thread as Handle));
    started.process as i64
}

/// The number of a process.
pub fn number_of(process: i64) -> i64 {
    GetProcessId(process as Handle).into()
}

/// Waits for a process. Returns its exit code, or a number that is larger than all of them if it
/// still runs after that many milliseconds.
pub fn result_of(process: i64, milliseconds: i64) -> i64 {
    const TOO_LATE: u32 = 258;
    const STILL_RUNS: i64 = 1 << 32;
    let process = process as Handle;
    let mut code = 0;
    match WaitForSingleObject(process, u32::try_from(milliseconds).unwrap_or(FOREVER)) {
        0 if GetExitCodeProcess(process, &mut code) != 0 => code.into(),
        TOO_LATE => STILL_RUNS,
        _ => failed().into(),
    }
}

/// Ends a process, which has no say in it.
pub fn end(process: i64, code: u32) -> c_int {
    by_system(TerminateProcess(process as Handle, code))
}

/// Gives back the handle of a process.
pub fn forget(process: i64) -> i64 {
    drop(Open(process as Handle));
    0
}
