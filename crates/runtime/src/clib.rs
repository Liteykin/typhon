//! Functions of the C library for memory, mathematics and searching bytes.

#[cfg(any(windows, test))]
use alloc::vec;
use core::ffi::{c_int, c_void};

// Windows has several C libraries. CPython uses this one, and the last digits depend on it.
#[cfg_attr(windows, link(name = "ucrtbase", kind = "raw-dylib"))]
unsafe extern "C" {
    pub fn malloc(size: usize) -> *mut c_void;
    pub fn calloc(count: usize, size: usize) -> *mut c_void;
    pub fn realloc(memory: *mut c_void, size: usize) -> *mut c_void;
    pub fn free(memory: *mut c_void);

    fn memchr(all: *const c_void, byte: c_int, size: usize) -> *const c_void;
    #[cfg(unix)]
    fn memmem(all: *const c_void, size: usize, part: *const c_void, part_size: usize) -> *const c_void;

    // None of these accesses memory. LLVM knows some of them, and replaces them with an instruction
    // if there is one.
    pub safe fn acos(x: f64) -> f64;
    pub safe fn acosh(x: f64) -> f64;
    pub safe fn asin(x: f64) -> f64;
    pub safe fn asinh(x: f64) -> f64;
    pub safe fn atan(x: f64) -> f64;
    pub safe fn atan2(y: f64, x: f64) -> f64;
    pub safe fn atanh(x: f64) -> f64;
    pub safe fn cos(x: f64) -> f64;
    pub safe fn cosh(x: f64) -> f64;
    pub safe fn erf(x: f64) -> f64;
    pub safe fn erfc(x: f64) -> f64;
    pub safe fn exp(x: f64) -> f64;
    pub safe fn exp2(x: f64) -> f64;
    pub safe fn expm1(x: f64) -> f64;
    pub safe fn floor(x: f64) -> f64;
    pub safe fn fma(x: f64, y: f64, z: f64) -> f64;
    pub safe fn fmod(x: f64, y: f64) -> f64;
    pub safe fn hypot(x: f64, y: f64) -> f64;
    pub safe fn ldexp(x: f64, power: c_int) -> f64;
    pub safe fn log(x: f64) -> f64;
    pub safe fn log10(x: f64) -> f64;
    pub safe fn log1p(x: f64) -> f64;
    pub safe fn log2(x: f64) -> f64;
    pub safe fn pow(x: f64, y: f64) -> f64;
    pub safe fn remainder(x: f64, y: f64) -> f64;
    pub safe fn round(x: f64) -> f64;
    pub safe fn sin(x: f64) -> f64;
    pub safe fn sinh(x: f64) -> f64;
    pub safe fn tan(x: f64) -> f64;
    pub safe fn tanh(x: f64) -> f64;
    pub safe fn trunc(x: f64) -> f64;
    safe fn cbrt(x: f64) -> f64;
}

/// The cube root. On Linux, Rust links a `cbrt` of its own into `typhon`, whose last digits are
/// different.
pub fn cube_root(x: f64) -> f64 {
    #[cfg(all(target_os = "linux", not(standalone)))]
    {
        use core::{mem::transmute, ptr, sync::atomic::*};
        unsafe extern "C" {
            fn dlsym(library: *mut c_void, name: *const core::ffi::c_char) -> *mut c_void;
        }
        static FOUND: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());
        let mut found = FOUND.load(Ordering::Relaxed);
        if found.is_null() {
            // SAFETY: the name ends with a zero, and no library means all of them.
            found = unsafe { dlsym(ptr::null_mut(), c"cbrt".as_ptr()) };
            FOUND.store(found, Ordering::Relaxed);
        }
        if !found.is_null() {
            // SAFETY: that's the type of `cbrt` in C.
            return unsafe { transmute::<*mut c_void, extern "C" fn(f64) -> f64>(found) }(x);
        }
    }
    cbrt(x)
}

/// The sine and the cosine, for code that needs both. CPython's compiler asks for them together, and
/// the C library of macOS then gives another last digit for a few numbers.
#[cfg(target_os = "macos")]
pub fn sine_and_cosine(x: f64) -> (f64, f64) {
    #[repr(C)]
    struct Pair {
        sine: f64,
        cosine: f64,
    }
    unsafe extern "C" {
        safe fn __sincos_stret(x: f64) -> Pair;
    }
    let pair = __sincos_stret(x);
    (pair.sine, pair.cosine)
}

#[cfg(not(target_os = "macos"))]
pub fn sine_and_cosine(x: f64) -> (f64, f64) {
    (sin(x), cos(x))
}

/// The index of the first such byte.
pub fn find_byte(all: &[u8], byte: u8) -> Option<usize> {
    // SAFETY: the pointer and the size describe the bytes.
    let found = unsafe { memchr(all.as_ptr().cast(), byte.into(), all.len()) };
    (!found.is_null()).then(|| found.addr() - all.as_ptr().addr())
}

/// The index where a part first starts.
pub fn find_bytes(all: &[u8], part: &[u8]) -> Option<usize> {
    match *part {
        [] => return Some(0),
        [byte] => return find_byte(all, byte),
        _ => {}
    }
    #[cfg(unix)]
    {
        // SAFETY: the pointers and the sizes describe the two.
        let found = unsafe { memmem(all.as_ptr().cast(), all.len(), part.as_ptr().cast(), part.len()) };
        (!found.is_null()).then(|| found.addr() - all.as_ptr().addr())
    }
    #[cfg(windows)]
    find_in_steps(all, part)
}

/// The same without the C library. The number of steps grows like the sizes, even if the part nearly
/// starts everywhere.
#[cfg(any(windows, test))]
fn find_in_steps(all: &[u8], part: &[u8]) -> Option<usize> {
    if part.len() <= 32 {
        // Comparing so few bytes takes hardly longer than a step below, and needs no memory.
        let mut at = 0;
        loop {
            at += find_byte(all.get(at..)?, part[0])?;
            if all[at..].starts_with(part) {
                return Some(at);
            }
            at += 1;
        }
    }
    // For each start of the part, how much of its end is a start of the part too. After a
    // difference, that much is still the same.
    let mut starts = vec![0; part.len()];
    let mut same = 0;
    for at in 1..part.len() {
        while same > 0 && part[at] != part[same] {
            same = starts[same - 1];
        }
        same += (part[at] == part[same]) as usize;
        starts[at] = same;
    }
    let (mut at, mut same) = (0, 0);
    while same < part.len() {
        match all.get(at)? {
            byte if *byte == part[same] => (at, same) = (at + 1, same + 1),
            _ if same > 0 => same = starts[same - 1],
            _ => at += find_byte(&all[at..], part[0])?,
        }
    }
    Some(at - part.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_are_found_where_they_first_start() {
        let all = b"aabaabaaabaabaabab".repeat(3);
        for size in 2..=all.len() {
            for from in 0..=all.len() - size {
                let part = &all[from..from + size];
                let first = all.windows(size).position(|other| other == part);
                assert_eq!((find_in_steps(&all, part), find_bytes(&all, part)), (first, first));
            }
        }
        for part in [&b"abb"[..], &[b"aab".repeat(12), b"b".to_vec()].concat(), &all.repeat(2)] {
            assert_eq!(find_in_steps(&all, part), None);
        }
    }
}
