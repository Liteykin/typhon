//! Consoles, which read and write UTF-16.

use super::*;

/// The least room for reading from a console.
pub const LEAST: usize = 3 * 4;

/// Where the text is on the screen, and how large the window is.
#[repr(C)]
#[derive(Default)]
struct Screen {
    size: [i16; 2],
    cursor: [i16; 2],
    attributes: u16,
    /// Left, top, right and bottom.
    window: [i16; 4],
    largest: [i16; 2],
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    safe fn GetConsoleMode(console: Handle, mode: &mut u32) -> c_int;
    safe fn SetConsoleMode(console: Handle, mode: u32) -> c_int;
    safe fn GetConsoleScreenBufferInfo(console: Handle, screen: &mut Screen) -> c_int;
    fn ReadConsoleW(console: Handle, to: *mut u16, size: u32, count: &mut u32, control: *const c_void) -> c_int;
    fn WriteConsoleW(console: Handle, from: *const u16, size: u32, count: &mut u32, unused: *const c_void) -> c_int;
}

/// The console that a file is, if it is one.
pub fn of(file: c_int) -> Option<Handle> {
    let console = is_terminal(file).then(|| handle_of(file)).flatten()?;
    (GetConsoleMode(console, &mut 0) != 0).then_some(console)
}

/// Lets a console show the colors that a program writes.
pub fn understand_colors(file: c_int) {
    const UNDERSTANDS: u32 = 4;
    let mut mode = 0;
    if matches!(file, 1 | 2)
        && let Some(console) = of(file)
        && GetConsoleMode(console, &mut mode) != 0
    {
        SetConsoleMode(console, mode | UNDERSTANDS);
    }
}

/// Reads a line, or a part of it. Returns the number of bytes, or a negative one after a failure.
/// `to` must have at least the size [`LEAST`].
pub fn read(console: Handle, to: &mut [MaybeUninit<u8>]) -> isize {
    const END: u16 = 0x1A;
    const STOPPED: u32 = 995;
    // Every unit needs at most 3 bytes, and one more is read below.
    let mut units = vec![0u16; (to.len() / 3).min(8192)];
    let room = units.len() - 1;
    let mut read = |from: usize, most: usize| {
        let mut count = 0;
        let to = units[from..from + most].as_mut_ptr();
        // Only the error says that a key has ended the reading.
        SetLastError(0);
        // SAFETY: the pointer and the size describe a part of `units`.
        unsafe { ReadConsoleW(console, to, most as u32, &mut count, null()) };
        let end = from + count as usize;
        (if count == 0 { GetLastError() } else { 0 }, end, units[end.saturating_sub(1)])
    };
    let signal = triggers::next_signal();
    let (mut failure, mut count, last) = read(0, room);
    if failure == 0 && (0xD800..0xDC00).contains(&last) {
        // The other half of the last letter is still there.
        (failure, count, _) = read(count, 1);
    }
    if failure == STOPPED {
        // It was Ctrl+C. The signal comes a little later, in another thread, unless the program
        // ignores it.
        WaitForSingleObject(signal, 100);
        return fail_with(INTERRUPTED) as isize;
    }
    if failure != 0 {
        return fail_with(-(failure as c_int)) as isize;
    }
    if units[0] == END {
        return 0;
    }
    let text = String::from_utf16_lossy(&units[..count]);
    to[..text.len()].write_copy_of_slice(text.as_bytes());
    text.len() as isize
}

/// Up to three bytes of a letter whose other bytes haven't come yet, and their number.
static REST: AtomicU32 = AtomicU32::new(0);

/// Writes text. Returns the number of bytes, or a negative one after a failure.
pub fn write(console: Handle, bytes: &[u8]) -> isize {
    let [first, second, third, count] = REST.swap(0, Relaxed).to_le_bytes();
    let all = [&[first, second, third][..count as usize], bytes].concat();
    let tail = all.utf8_chunks().last().map_or(&[][..], |part| part.invalid());
    let is_unfinished = core::str::from_utf8(tail).is_err_and(|wrong| wrong.error_len().is_none());
    let (now, later) = all.split_at(if is_unfinished { all.len() - tail.len() } else { all.len() });
    if let Some(&last) = later.last() {
        let at = |index: usize| later.get(index).copied().unwrap_or(last);
        REST.store(u32::from_le_bytes([at(0), at(1), at(2), later.len() as u8]), Relaxed);
    }
    let units: Vec<u16> = String::from_utf8_lossy(now).encode_utf16().collect();
    let mut left = &units[..];
    while !left.is_empty() {
        let (most, mut count) = (left.len().min(1 << 14) as u32, 0);
        // SAFETY: the pointer and the size describe a part of `units`.
        if by_system(unsafe { WriteConsoleW(console, left.as_ptr(), most, &mut count, null()) }) < 0 {
            return -1;
        }
        left = &left[count as usize..];
    }
    bytes.len() as isize
}

/// The number of lines and columns of a terminal, or `None` if the file isn't one.
pub fn size_of_terminal(file: c_int) -> Option<[u16; 2]> {
    let Some(console) = handle_of(file) else {
        fail_with(BAD_FILE);
        return None;
    };
    let mut screen = Screen::default();
    let [left, top, right, bottom] = match by_system(GetConsoleScreenBufferInfo(console, &mut screen)) {
        0 => screen.window,
        _ => return None,
    };
    Some([bottom - top + 1, right - left + 1].map(|size| size as u16))
}
