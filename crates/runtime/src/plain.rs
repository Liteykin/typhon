//! Structs of numbers that the library keeps in a `bytearray`.

/// Types that are made of numbers and nothing else.
///
/// # Safety
/// Any bits have to be a value of the type.
pub unsafe trait Plain {}

// SAFETY: it is an integer.
unsafe impl Plain for u32 {}

/// The values in some bytes. There are none if the bytes aren't aligned.
pub fn as_plain<T: Plain>(bytes: &mut [u8]) -> &mut [T] {
    // SAFETY: any bits are a value.
    let (before, values, _) = unsafe { bytes.align_to_mut() };
    if before.is_empty() { values } else { &mut [] }
}

/// Splits off a value at the start.
pub fn first<T: Plain>(bytes: &mut [u8]) -> (&mut T, &mut [u8]) {
    let (first, rest) = bytes.split_at_mut(size_of::<T>());
    (&mut as_plain(first)[0], rest)
}
