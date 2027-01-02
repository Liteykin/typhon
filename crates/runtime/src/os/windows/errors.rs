//! Why something failed.
//!
//! The C library has the error numbers of C. The system has numbers of its own, and Python shows
//! those, but it also says which one of C is closest. So one number stands for both here: it is
//! below 0 if it comes from the system.

use super::*;

pub const NOT_ALLOWED: c_int = 1;
pub const NOT_FOUND: c_int = 2;
pub const INTERRUPTED: c_int = 4;
pub const BAD_FILE: c_int = 9;
/// What Python says if it should open a number without a file.
pub const NO_FILE: c_int = -6;
/// What Python says about a path with a zero.
pub const HAS_ZERO: &str = "embedded null character";
/// Something would have to wait.
pub const BUSY: c_int = 11;
pub const FORBIDDEN: c_int = 13;
pub const EXISTS: c_int = 17;
pub const NO_FOLDER: c_int = 20;
pub const IS_FOLDER: c_int = 21;
pub const WRONG_ARGUMENT: c_int = 22;
pub const NO_PLACES: c_int = 29;
pub const BROKEN_PIPE: c_int = 32;

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn FormatMessageW(
        how: u32,
        source: *const c_void,
        number: u32,
        language: u32,
        to: *mut u16,
        size: u32,
        values: *const c_void,
    ) -> u32;
}

#[link(name = "ucrtbase", kind = "raw-dylib")]
unsafe extern "C" {
    safe fn _errno() -> &'static Cell<c_int>;
    fn strerror(number: c_int) -> *const c_char;
}

static LAST: AtomicI32 = AtomicI32::new(0);

/// The number for why the last function failed.
pub fn last_error() -> c_int {
    LAST.load(Relaxed)
}

/// Fails for a reason that is known.
pub fn fail_with(number: c_int) -> c_int {
    LAST.store(number, Relaxed);
    -1
}

/// Fails for the reason that the system gave last.
pub fn failed() -> c_int {
    fail_with(-(GetLastError() as c_int))
}

/// The result of a function of the system, which returns 0 after a failure.
pub fn by_system(result: c_int) -> c_int {
    if result == 0 { failed() } else { 0 }
}

/// The result of a function of the C library, which returns less than 0 after a failure.
pub fn by_library<N: Into<i64> + Copy>(result: N) -> N {
    if result.into() < 0 {
        fail_with(_errno().get());
    }
    result
}

/// The error number of C for a number.
pub fn meaning(number: c_int) -> c_int {
    match -number {
        ..=0 => number,
        2 | 3 | 15 | 18 | 53 | 67 | 161 | 206 => NOT_FOUND,
        4 => 24,
        5 | 16 | 19..=36 | 65 | 82 | 83 | 108 | 132 | 158 | 167 => FORBIDDEN,
        6 | 114 | 130 => BAD_FILE,
        7..=9 | 1816 => 12,
        10 => 7,
        11 | 188..=202 => 8,
        17 => 18,
        80 | 183 => EXISTS,
        89 | 164 | 215 => BUSY,
        109 | 232 => BROKEN_PIPE,
        112 => 28,
        128 | 129 => 10,
        145 => 41,
        258 => 138,
        267 => NO_FOLDER,
        1113 => 42,
        // Those of connections have their own numbers in C as well, unless they are older.
        same @ (10004 | 10009 | 10013 | 10014 | 10022 | 10024) => same - 10000,
        same @ 10000..12000 => same,
        _ => WRONG_ARGUMENT,
    }
}

/// The text for a number.
pub fn explain(number: c_int) -> String {
    if number >= 0 {
        // SAFETY: there is a text for any number, and it stays until the next call.
        return unsafe { CStr::from_ptr(strerror(number)) }.to_string_lossy().into_owned();
    }
    const FROM_SYSTEM: u32 = 0x1000;
    const WITHOUT_VALUES: u32 = 0x200;
    // SAFETY: the pointer and the size describe the buffer, and the text needs no values.
    let text = text_from(|to, size| unsafe {
        FormatMessageW(FROM_SYSTEM | WITHOUT_VALUES, null(), -number as u32, 0, to, size, null())
    });
    match text {
        Some(text) => text.trim_end_matches(|letter| letter <= ' ' || letter == '.').into(),
        None => format!("Windows Error 0x{:x}", -number),
    }
}

/// What Python says about a number.
pub fn describe(number: c_int) -> String {
    match number {
        0.. => format!("[Errno {number}] {}", explain(number)),
        _ => format!("[WinError {}] {}", -number, explain(number)),
    }
}

/// The number in such a message.
pub fn number_in(message: &str) -> Option<c_int> {
    let (kind, number) = message.strip_prefix('[')?.split_once(']')?.0.split_once(' ')?;
    let number: c_int = number.parse().ok()?;
    match kind {
        "Errno" => Some(number),
        "WinError" => Some(-number),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_has_its_number() {
        for number in [2, -2, -267, 9] {
            assert_eq!(number_in(&describe(number)), Some(number));
        }
        assert_eq!(number_in("[Other 2] text"), None);
        assert_eq!([-3, -5, -10061, -9999, 9].map(meaning), [NOT_FOUND, FORBIDDEN, 10061, WRONG_ARGUMENT, 9]);
        // Windows supplies the message in the user's language.
        let system = format!("{}", std::io::Error::from_raw_os_error(2));
        let message = system.strip_suffix(" (os error 2)").expect("the system error includes its number");
        assert_eq!(describe(-2), format!("[WinError 2] {}", message.trim_end_matches('.')));
    }
}
