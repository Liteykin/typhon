//! Files and folders.

use super::*;
use core::ffi::CStr;

const READ_ONLY: u32 = 0x1;
const FOLDER: u32 = 0x10;
const LEADS_ELSEWHERE: u32 = 0x400;
/// What [`GetFileAttributesW`] returns after a failure.
const NO_ATTRIBUTES: u32 = u32::MAX;

/// The kinds of files that lead elsewhere.
const LINK: u32 = 0xA000_000C;
const JUNCTION: u32 = 0xA000_0003;

const READ_ATTRIBUTES: u32 = 0x80;
const WRITE_ATTRIBUTES: u32 = 0x100;
const READ: u32 = 0x8000_0000;
const OPEN_EXISTING: u32 = 3;
const ALSO_FOLDERS: u32 = 0x0200_0000;
const LINK_ITSELF: u32 = 0x0020_0000;

/// A kind of open file.
const ON_DISK: u32 = 1;
const DEVICE: u32 = 2;
const PIPE: u32 = 3;

/// What a folder says about one of its files.
#[repr(C)]
struct Found {
    attributes: u32,
    made: [u32; 2],
    read: [u32; 2],
    changed: [u32; 2],
    size: [u32; 2],
    kind: u32,
    other: u32,
    name: [u16; 260],
    short_name: [u16; 14],
}

const NOTHING_FOUND: Found = Found {
    attributes: 0,
    made: [0; 2],
    read: [0; 2],
    changed: [0; 2],
    size: [0; 2],
    kind: 0,
    other: 0,
    name: [0; 260],
    short_name: [0; 14],
};

/// What an open file says about itself.
#[repr(C)]
#[derive(Default)]
struct Known {
    attributes: u32,
    made: [u32; 2],
    read: [u32; 2],
    changed: [u32; 2],
    disk: u32,
    size: [u32; 2],
    names: u32,
    number: [u32; 2],
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    safe fn CreateFileW(
        path: Start,
        access: u32,
        shared: u32,
        security: Option<&Security>,
        how: u32,
        flags: u32,
        like: Handle,
    ) -> Handle;
    safe fn CloseHandle(handle: Handle) -> c_int;
    safe fn GetFileInformationByHandle(file: Handle, known: &mut Known) -> c_int;
    fn GetFinalPathNameByHandleW(file: Handle, to: *mut u16, size: u32, how: u32) -> u32;
    fn GetFullPathNameW(path: Start, size: u32, to: *mut u16, name: *mut *mut u16) -> u32;
    safe fn GetDriveTypeW(disk: Start) -> u32;
    safe fn GetDiskFreeSpaceExW(
        path: Start,
        own: Option<&mut u64>,
        total: Option<&mut u64>,
        free: Option<&mut u64>,
    ) -> c_int;
    fn GetVolumePathNameW(path: Start, to: *mut u16, size: u32) -> c_int;
    fn LCMapStringEx(
        locale: *const u16,
        how: u32,
        text: Start,
        size: c_int,
        to: *mut u16,
        room: c_int,
        version: *const c_void,
        other: *const c_void,
        order: isize,
    ) -> c_int;
    fn GetFileInformationByHandleEx(file: Handle, what: c_int, to: *mut c_void, size: u32) -> c_int;
    safe fn FindFirstFileW(pattern: Start, found: &mut Found) -> Handle;
    fn FindNextFileW(search: Handle, found: &mut Found) -> c_int;
    fn FindClose(search: Handle) -> c_int;
    safe fn GetFileAttributesW(path: Start) -> u32;
    safe fn SetFileAttributesW(path: Start, attributes: u32) -> c_int;
    safe fn SetCurrentDirectoryW(path: Start) -> c_int;
    fn GetCurrentDirectoryW(size: u32, to: *mut u16) -> u32;
    safe fn CreateDirectoryW(path: Start, security: Option<&Security>) -> c_int;
    safe fn RemoveDirectoryW(path: Start) -> c_int;
    safe fn DeleteFileW(path: Start) -> c_int;
    safe fn MoveFileExW(from: Start, to: Start, how: u32) -> c_int;
    safe fn CopyFileW(from: Start, to: Start, only_new: c_int) -> c_int;
    safe fn CreateSymbolicLinkW(link: Start, target: Start, flags: u32) -> u8;
    safe fn CreateHardLinkW(link: Start, target: Start, security: Option<&Security>) -> c_int;
    safe fn SetFileTime(file: Handle, made: Option<&i64>, read: Option<&i64>, changed: Option<&i64>) -> c_int;
    fn DeviceIoControl(
        file: Handle,
        what: u32,
        input: *const c_void,
        input_size: u32,
        output: *mut u8,
        output_size: u32,
        size: &mut u32,
        later: *const c_void,
    ) -> c_int;
    fn LocalFree(memory: *mut c_void) -> *mut c_void;
}

#[link(name = "advapi32", kind = "raw-dylib")]
unsafe extern "system" {
    fn ConvertStringSecurityDescriptorToSecurityDescriptorW(
        text: Start,
        version: u32,
        to: &mut *mut c_void,
        size: *mut u32,
    ) -> c_int;
}

#[link(name = "ucrtbase", kind = "raw-dylib")]
unsafe extern "C" {
    fn _wopen(path: Start, flags: c_int, ...) -> c_int;
    fn _read(file: c_int, bytes: *mut c_void, size: u32) -> c_int;
    fn _write(file: c_int, bytes: *const c_void, size: u32) -> c_int;
    safe fn _lseeki64(file: c_int, offset: i64, whence: c_int) -> i64;
    safe fn _close(file: c_int) -> c_int;
    safe fn _isatty(file: c_int) -> c_int;
    safe fn _get_osfhandle(file: c_int) -> isize;
    safe fn _chsize_s(file: c_int, size: i64) -> c_int;
    pub safe fn _setmode(file: c_int, mode: c_int) -> c_int;
    safe fn _set_invalid_parameter_handler(handler: Refused) -> usize;
}

/// What the C library calls for arguments that make no sense, such as a file that isn't open.
type Refused = extern "C" fn(*const u16, *const u16, *const u16, u32, usize);

/// The function that was called fails after this. Without this, it would end the program.
extern "C" fn refused(_: *const u16, _: *const u16, _: *const u16, _: u32, _: usize) {}

/// What a file of the C library is for the system.
pub fn handle_of(file: c_int) -> Option<Handle> {
    let handle = _get_osfhandle(file) as Handle;
    (handle != NO_HANDLE && handle.addr() != usize::MAX - 1).then_some(handle)
}

/// Makes sure that a file has the bytes that the program writes. The C library would change the ends
/// of lines otherwise.
pub fn use_bytes(file: c_int) {
    _set_invalid_parameter_handler(refused);
    _setmode(file, BINARY);
    console::understand_colors(file);
}

/// Opens a file. Returns its number, or a negative one after a failure.
pub fn open_once(path: &CStr, flags: c_int, mode: c_int) -> isize {
    // SAFETY: only a mode can come after the flags.
    by_library(unsafe { _wopen(Path::from(path).start(), flags, mode) }) as isize
}

pub fn close(file: c_int) -> c_int {
    by_library(_close(file))
}

/// Moves the place in a file. Pipes and consoles have none, but `NUL` does.
pub fn lseek(file: c_int, offset: i64, whence: c_int) -> i64 {
    match handle_of(file) {
        None => fail_with(BAD_FILE).into(),
        Some(handle) if GetFileType(handle) == PIPE || console::of(file).is_some() => fail_with(NO_PLACES).into(),
        Some(_) => by_library(_lseeki64(file, offset, whence)),
    }
}

/// Changes the size of a file.
pub fn cut(file: c_int, size: i64) -> c_int {
    match _chsize_s(file, size) {
        0 => 0,
        failure => fail_with(failure),
    }
}

pub fn is_terminal(file: c_int) -> bool {
    _isatty(file) != 0
}

/// Reads once. Returns the number of bytes, or a negative one after a failure. This many are written
/// to the start of `to`.
pub fn read_once(file: c_int, to: &mut [MaybeUninit<u8>]) -> isize {
    if to.len() >= console::LEAST
        && let Some(console) = console::of(file)
    {
        return console::read(console, to);
    }
    let size = to.len().min(MOST_AT_ONCE) as u32;
    // SAFETY: the pointer and the size describe the bytes.
    by_library(unsafe { _read(file, to.as_mut_ptr().cast(), size) }) as isize
}

/// Writes once. Returns the number of bytes, or a negative one after a failure.
pub fn write_once(file: c_int, bytes: &[u8]) -> isize {
    if let Some(console) = console::of(file) {
        return console::write(console, bytes);
    }
    let size = bytes.len().min(MOST_AT_ONCE) as u32;
    // SAFETY: the pointer and the size describe the bytes.
    by_library(unsafe { _write(file, bytes.as_ptr().cast(), size) }) as isize
}

/// Writes text, whose lines end with `\n` in the program. Returns whether that worked.
pub fn write_text(file: c_int, text: &[u8]) -> bool {
    let mut all = Vec::with_capacity(text.len() + text.len() / 16);
    for (index, line) in text.split(|&byte| byte == b'\n').enumerate() {
        if index > 0 {
            all.extend(LINE_END.as_bytes());
        }
        all.extend(line);
    }
    write_all(file, &all)
}

pub fn chdir(path: Path) -> c_int {
    by_system(SetCurrentDirectoryW(path.start()))
}

/// The current folder.
pub fn folder_here() -> Option<String> {
    // SAFETY: the pointer and the size describe the buffer.
    text_from(|to, size| unsafe { GetCurrentDirectoryW(size, to) })
}

/// Who may do what with a new folder.
#[repr(C)]
struct Security {
    size: u32,
    descriptor: *mut c_void,
    is_inherited: c_int,
}

/// Makes a folder. If only its owner may use it, that also goes for administrators and the system.
/// All other modes mean nothing here.
pub fn mkdir(path: Path, mode: c_int) -> c_int {
    if mode != 0o700 {
        return by_system(CreateDirectoryW(path.start(), None));
    }
    let text = Path::from("D:P(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FA;;;OW)");
    let mut security = Security { size: size_of::<Security>() as u32, descriptor: null_mut(), is_inherited: 0 };
    // SAFETY: the system makes the descriptor, which lives until the folder is there.
    unsafe {
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(text.start(), 1, &mut security.descriptor, null_mut())
            == 0
        {
            return failed();
        }
        let result = by_system(CreateDirectoryW(path.start(), Some(&security)));
        LocalFree(security.descriptor);
        result
    }
}

pub fn rmdir(path: Path) -> c_int {
    by_system(RemoveDirectoryW(path.start()))
}

/// Removes a file, or a link. The system has another function for a link to a folder.
pub fn unlink(path: Path) -> c_int {
    let is_link = find(&path).is_some_and(|found| {
        found.attributes & (FOLDER | LEADS_ELSEWHERE) == FOLDER | LEADS_ELSEWHERE
            && matches!(found.kind, LINK | JUNCTION)
    });
    by_system(if is_link { RemoveDirectoryW(path.start()) } else { DeleteFileW(path.start()) })
}

/// Goes through the files of a folder.
struct Search(Handle);

impl Search {
    /// Finds the first file whose path fits.
    fn new(pattern: &Path) -> Option<(Search, Found)> {
        let mut found = NOTHING_FOUND;
        let search = FindFirstFileW(pattern.start(), &mut found);
        if search == NO_HANDLE {
            failed();
            return None;
        }
        Some((Search(search), found))
    }

    /// Finds the next one.
    fn next(&mut self) -> Option<Found> {
        let mut found = NOTHING_FOUND;
        // SAFETY: the search goes on until `self` goes away.
        (by_system(unsafe { FindNextFileW(self.0, &mut found) }) == 0).then_some(found)
    }
}

impl Drop for Search {
    fn drop(&mut self) {
        // SAFETY: only `self` refers to the search.
        unsafe { FindClose(self.0) };
    }
}

/// What the folder of a file says about it.
fn find(path: &Path) -> Option<Found> {
    Search::new(path).map(|(_, found)| found)
}

/// Changes whether a file can be written to, which is all that a mode means here.
pub fn chmod(path: Path, mode: c_int) -> c_int {
    let attributes = GetFileAttributesW(path.start());
    if attributes == NO_ATTRIBUTES {
        return failed();
    }
    let new = if mode & 0o200 != 0 { attributes & !READ_ONLY } else { attributes | READ_ONLY };
    by_system(SetFileAttributesW(path.start(), new))
}

/// Whether the program may use a file in this way. Everything that is there can be read.
pub fn access(path: Path, mode: c_int) -> c_int {
    const TO_WRITE: c_int = 2;
    let attributes = GetFileAttributesW(path.start());
    if attributes == NO_ATTRIBUTES {
        return failed();
    }
    if mode & TO_WRITE != 0 && attributes & READ_ONLY != 0 && attributes & FOLDER == 0 {
        return fail_with(FORBIDDEN);
    }
    0
}

/// Moves a file. This fails if there is another one with the new name.
pub fn rename(from: Path, to: Path) -> c_int {
    by_system(MoveFileExW(from.start(), to.start(), 0))
}

/// The same, but another file with the new name is gone after that.
pub fn replace(from: Path, to: Path) -> c_int {
    const REPLACE_EXISTING: u32 = 1;
    by_system(MoveFileExW(from.start(), to.start(), REPLACE_EXISTING))
}

/// Copies what is in a file, its attributes, and the time of its last change.
pub fn copy(from: Path, to: Path) -> c_int {
    by_system(CopyFileW(from.start(), to.start(), 0))
}

/// Makes a link to a file or a folder. The system wants to know which one it is, also if there is
/// nothing yet.
pub fn symlink(target: Path, link: Path, is_folder: bool) -> c_int {
    const TO_FOLDER: u32 = 1;
    const FOR_EVERYBODY: u32 = 2;
    let is_separator = |&letter: &u16| letter == u16::from(b'\\') || letter == u16::from(b'/');
    // The target is relative to the folder of the link.
    let is_absolute = target.0.first().is_some_and(is_separator) || target.0.get(1) == Some(&u16::from(b':'));
    let folder = if is_absolute { 0 } else { link.0.iter().rposition(is_separator).map_or(0, |at| at + 1) };
    let attributes = GetFileAttributesW(Path([&link.0[..folder], &target.0].concat()).start());
    let is_folder = is_folder || attributes != NO_ATTRIBUTES && attributes & FOLDER != 0;
    let flags = if is_folder { TO_FOLDER | FOR_EVERYBODY } else { FOR_EVERYBODY };
    by_system(CreateSymbolicLinkW(link.start(), target.start(), flags).into())
}

/// Makes another name for a file.
pub fn link(from: Path, to: Path) -> c_int {
    by_system(CreateHardLinkW(to.start(), from.start(), None))
}

/// An open file, or anything else of the system, that is closed when this goes away.
pub struct Open(pub Handle);

impl Open {
    /// Opens a file or a folder that must exist.
    fn new(path: &Path, access: u32, flags: u32) -> Option<Open> {
        let file = CreateFileW(path.start(), access, 0, None, OPEN_EXISTING, ALSO_FOLDERS | flags, null_mut());
        if file == NO_HANDLE {
            failed();
            return None;
        }
        Some(Open(file))
    }
}

impl Drop for Open {
    fn drop(&mut self) {
        CloseHandle(self.0);
    }
}

/// Asks a file for numbers. `what` is the system's number for the question.
fn ask<const N: usize>(file: Handle, what: c_int) -> Option<[u64; N]> {
    let mut answer = [0; N];
    // SAFETY: the pointer and the size describe `answer`.
    let result = unsafe { GetFileInformationByHandleEx(file, what, answer.as_mut_ptr().cast(), 8 * N as u32) };
    (by_system(result) == 0).then_some(answer)
}

/// The attributes of an open file, and what kind of file it is if it leads elsewhere.
fn kind_of(file: Handle) -> Option<[u32; 2]> {
    const ATTRIBUTES_AND_KIND: c_int = 9;
    ask(file, ATTRIBUTES_AND_KIND).map(|[both]| [both as u32, (both >> 32) as u32])
}

/// Sets when a file was last read and changed, or the link itself if the path is one and `follows`
/// is `false`. Without `times`, both are the current time.
pub fn set_times(path: &CStr, times: Option<&[Moment; 2]>, follows: bool) -> c_int {
    let itself = if follows { 0 } else { LINK_ITSELF };
    let Some(file) = Open::new(&path.into(), WRITE_ATTRIBUTES, itself) else { return -1 };
    let [read, changed] = match times {
        Some(times) => times.each_ref().map(Moment::ticks),
        None => [Moment::from(time_of(0)).ticks(); 2],
    };
    by_system(SetFileTime(file.0, None, Some(&read), Some(&changed)))
}

/// The target of a symbolic link or a junction. It is empty for files that lead elsewhere in another
/// way.
pub fn target_of(path: &CStr) -> Option<Vec<u8>> {
    const GET_TARGET: u32 = 0x9_00A8;
    let file = Open::new(&path.into(), READ_ATTRIBUTES, LINK_ITSELF)?;
    let mut answer = vec![0u8; 16 << 10];
    let mut size = 0;
    // SAFETY: the pointer and the size describe `answer`.
    let result = unsafe {
        let room = answer.len() as u32;
        DeviceIoControl(file.0, GET_TARGET, null(), 0, answer.as_mut_ptr(), room, &mut size, null())
    };
    if by_system(result) < 0 {
        return None;
    }
    let number = |at: usize| usize::from(u16::from_le_bytes([answer[at], answer[at + 1]]));
    let start = match u32::from_le_bytes([answer[0], answer[1], answer[2], answer[3]]) {
        LINK => 20,
        JUNCTION => 16,
        _ => return Some(Vec::new()),
    };
    let name = &answer[start + number(8)..][..number(10)];
    let name: Vec<u16> = name.as_chunks().0.iter().map(|&unit| u16::from_le_bytes(unit)).collect();
    let name = String::from_utf16_lossy(&name);
    // The system writes the start of an absolute path in its own way.
    Some(name.strip_prefix("\\??\\").map_or(name.clone(), |rest| format!("\\\\?\\{rest}")).into_bytes())
}

/// Whether a disk is a Dev Drive, which is made for the files of developers.
fn is_dev_drive(disk: &Path) -> bool {
    const FIXED: u32 = 3;
    const GET_STATE: u32 = 0x9_023C;
    const DEV_DRIVE: u32 = 0x2000;
    if GetDriveTypeW(disk.start()) != FIXED {
        return false;
    }
    let Some(file) = Open::new(disk, READ_ATTRIBUTES, 0) else { return false };
    let (question, mut answer, mut size) = ([0, DEV_DRIVE, 1, 0], [0u32; 4], 0);
    let room = size_of_val(&answer) as u32;
    // SAFETY: the pointers and the size describe `question` and `answer`.
    let result = unsafe {
        let (from, to) = (question.as_ptr().cast(), answer.as_mut_ptr().cast());
        DeviceIoControl(file.0, GET_STATE, from, room, to, room, &mut size, null())
    };
    result != 0 && answer[0] & DEV_DRIVE != 0
}

/// Whether a path is a junction, which leads to another folder.
pub fn is_junction(path: &CStr) -> bool {
    let file = Open::new(&path.into(), READ_ATTRIBUTES, LINK_ITSELF);
    file.and_then(|file| kind_of(file.0)).is_some_and(|[_, kind]| kind == JUNCTION)
}

/// A path that the system makes from another one: the whole path, the one of the file itself after
/// all links, the folder where its disk starts, its last name as the folder writes it, the path in
/// small letters, the folder where its disk starts if that is a Dev Drive, or how much its disk holds
/// and how much of that is free. `None` after a failure.
pub fn whole(name: &CStr, what: i64) -> Option<String> {
    const SMALL_LETTERS: u32 = 0x100;
    const NOT_A_FOLDER: c_int = 267;
    let path = Path::from(name);
    match what {
        // SAFETY: the pointer and the size describe the buffer.
        0 => text_from(|to, size| unsafe { GetFullPathNameW(path.start(), size, to, null_mut()) }),
        1 => {
            let file = Open::new(&path, 0, 0)?;
            // SAFETY: the pointer and the size describe the buffer.
            text_from(|to, size| unsafe { GetFinalPathNameByHandleW(file.0, to, size, 0) })
        }
        2 => {
            // It isn't longer than the whole path.
            let mut folder = vec![0u16; path.0.len().max(260) + 1];
            // SAFETY: the pointer and the size describe the buffer.
            let result = unsafe { GetVolumePathNameW(path.start(), folder.as_mut_ptr(), folder.len() as u32) };
            (by_system(result) == 0).then(|| until_zero(&folder))
        }
        3 => find(&path).map(|found| until_zero(&found.name)),
        5 => whole(name, 2).filter(|disk| is_dev_drive(&disk.as_str().into())),
        6 => {
            let (mut total, mut free) = (0u64, 0u64);
            let mut ask = |path: &Path| GetDiskFreeSpaceExW(path.start(), None, Some(&mut total), Some(&mut free));
            let mut result = by_system(ask(&path));
            if result != 0 && last_error() == -NOT_A_FOLDER {
                // The folder of a file is on the same disk.
                let name = name.to_string_lossy();
                result = by_system(ask(&name[..name.rfind(['\\', '/']).unwrap_or(0)].into()));
            }
            (result == 0).then(|| format!("{total} {free}"))
        }
        _ => {
            let size = path.0.len() as c_int;
            let mut small = vec![0u16; path.0.len()];
            // SAFETY: the pointers and the sizes describe the texts, and each letter stays one.
            let result = unsafe {
                LCMapStringEx(
                    [0].as_ptr(),
                    SMALL_LETTERS,
                    path.start(),
                    size,
                    small.as_mut_ptr(),
                    size,
                    null(),
                    null(),
                    0,
                )
            };
            (by_system(result) == 0).then(|| until_zero(&small))
        }
    }
}

/// What the system knows about a file.
pub struct Details {
    /// The number of a file has 128 bits on some disks.
    numbers: [u128; 7],
    times: [i64; 3],
}

const FOLDER_MODE: u128 = 0o40_000;
const DEVICE_MODE: u128 = 0o20_000;
const PIPE_MODE: u128 = 0o10_000;
const FILE_MODE: u128 = 0o100_000;
const LINK_MODE: u128 = 0o120_000;

fn both([low, high]: [u32; 2]) -> u64 {
    u64::from(high) << 32 | u64::from(low)
}

/// The type of a file and its permissions, which follow from its attributes.
fn mode_of(attributes: u32, kind: u32) -> u128 {
    let what = match () {
        _ if attributes & LEADS_ELSEWHERE != 0 && kind == LINK => LINK_MODE,
        _ if attributes & FOLDER != 0 => FOLDER_MODE,
        _ => FILE_MODE,
    };
    let all_can_run = if attributes & FOLDER != 0 { 0o111 } else { 0 };
    what | if attributes & READ_ONLY != 0 { 0o444 } else { 0o666 } | all_can_run
}

impl Details {
    /// The details of a file, or of the link itself if the path is one and `follows` is `false`.
    pub fn of(path: &CStr, follows: bool) -> Option<Details> {
        const FORBIDDEN: c_int = -5;
        const IN_USE: c_int = -32;
        const WRONG_ARGUMENT: c_int = -87;
        const LEADS_NOWHERE: c_int = -1920;
        const STANDS_FOR_ANOTHER: u32 = 0x2000_0000;
        let kind = |file: &Open| kind_of(file.0).map_or(0, |[_, kind]| kind);
        let name = Path::from(path);
        let mut file = Open::new(&name, READ_ATTRIBUTES, if follows { 0 } else { LINK_ITSELF });
        if file.is_none() {
            file = match last_error() {
                // The console wants to be read.
                WRONG_ARGUMENT => Open::new(&name, READ_ATTRIBUTES | READ, if follows { 0 } else { LINK_ITSELF }),
                // Only the system knows where an app is, but the file for it is there.
                LEADS_NOWHERE if follows => {
                    Open::new(&name, READ_ATTRIBUTES, LINK_ITSELF).filter(|file| kind(file) & STANDS_FOR_ANOTHER == 0)
                }
                _ => None,
            };
        }
        let Some(file) = file else {
            let reason = last_error();
            if !matches!(reason, FORBIDDEN | IN_USE) {
                return None;
            }
            // The folder knows most of it too.
            let found = find(&name).filter(|found| !follows || found.attributes & LEADS_ELSEWHERE == 0);
            if found.is_none() {
                fail_with(reason);
            }
            return found.map(|found| Details::with_name(Details::found(&found), path));
        };
        // Only links can be looked at themselves. Files in a cloud, for example, look like links to
        // the system, but the program wants to know about the file.
        if !follows && kind(&file) != 0 && kind(&file) & STANDS_FOR_ANOTHER == 0 {
            return Details::of(path, true);
        }
        Details::of_handle(file.0).map(|details| Details::with_name(details, path))
    }

    pub fn of_open(file: c_int) -> Option<Details> {
        let Some(handle) = handle_of(file) else {
            fail_with(BAD_FILE);
            return None;
        };
        Details::of_handle(handle)
    }

    fn of_handle(file: Handle) -> Option<Details> {
        const NUMBERS: c_int = 18;
        let mode = match GetFileType(file) {
            ON_DISK => 0,
            DEVICE => DEVICE_MODE,
            PIPE => PIPE_MODE,
            _ => {
                failed();
                return None;
            }
        };
        if mode != 0 {
            return Some(Details { numbers: [mode, 0, 0, 0, 0, 0, 0], times: [0; 3] });
        }
        let mut known = Known::default();
        if by_system(GetFileInformationByHandle(file, &mut known)) < 0 {
            return None;
        }
        let [_, kind] = kind_of(file).unwrap_or_default();
        // Not every kind of disk has these larger numbers.
        let [disk, number] = match ask(file, NUMBERS) {
            Some([disk, low, high]) => [disk.into(), u128::from(high) << 64 | u128::from(low)],
            None => [known.disk.into(), both([known.number[1], known.number[0]]).into()],
        };
        let size = both([known.size[1], known.size[0]]).into();
        Some(Details {
            numbers: [mode_of(known.attributes, kind), number, disk, known.names.into(), 0, 0, size],
            times: [known.read, known.changed, known.made].map(|time| nanoseconds_of(both(time) as i64)),
        })
    }

    fn found(found: &Found) -> Details {
        let size = both([found.size[1], found.size[0]]).into();
        Details {
            numbers: [mode_of(found.attributes, found.kind), 0, 0, 0, 0, 0, size],
            times: [found.read, found.changed, found.made].map(|time| nanoseconds_of(both(time) as i64)),
        }
    }

    /// The name says which files are programs.
    fn with_name(mut self, path: &CStr) -> Details {
        let path = path.to_bytes();
        let end = path.len().checked_sub(4).map(|start| path[start..].to_ascii_lowercase());
        if self.numbers[0] & 0o170_000 == FILE_MODE
            && end.is_some_and(|end| matches!(&end[..], b".exe" | b".bat" | b".cmd" | b".com"))
        {
            self.numbers[0] |= 0o111;
        }
        self
    }

    /// The type and the permissions of the file, its number and the one of its disk, the number of
    /// its names, its user and its group, and its size.
    pub fn numbers(&self) -> [u128; 7] {
        self.numbers
    }

    /// When the file was last read, when it was changed, and when it was made, in nanoseconds.
    pub fn times(&self) -> [i64; 3] {
        self.times
    }
}

/// What is in a folder: a number for the kind of each entry, and its name. `None` after a failure.
pub fn entries(path: &CStr) -> Option<Vec<(u8, Vec<u8>)>> {
    const NOT_FOUND: c_int = -2;
    const NO_MORE: c_int = -18;
    let path = path.to_string_lossy();
    let between = if path.ends_with(['\\', '/', ':']) { "" } else { "\\" };
    let Some((mut search, first)) = Search::new(&format!("{path}{between}*").as_str().into()) else {
        // An empty disk is a folder without anything in it.
        return matches!(last_error(), NOT_FOUND | NO_MORE).then(Vec::new);
    };
    let entry = |found: Found| {
        let kind = match mode_of(found.attributes, found.kind) & 0o170_000 {
            FOLDER_MODE => 4,
            LINK_MODE => 10,
            _ => 8,
        };
        (kind, until_zero(&found.name).into_bytes())
    };
    let all = core::iter::successors(Some(first), |_| search.next()).map(entry).collect();
    (last_error() == NO_MORE).then_some(all)
}
