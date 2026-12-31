//! What a language and a country expect of texts, numbers and dates, as the system knows it.

use super::text_at;
use crate::late::late;
use alloc::{string::String, vec, vec::Vec};
use core::ffi::{CStr, c_char, c_int};
use core::ptr;

/// How numbers and sums of money are written: the texts first, then the numbers. More follows.
#[repr(C)]
struct Numbers {
    texts: [*const c_char; 10],
    numbers: [c_char; 8],
}

late! {
    safe fn nl_langinfo(item: c_int) -> *const c_char;
    safe fn localeconv() -> &'static Numbers;
}

late! {
    fn setlocale(category: c_int, name: *const c_char) -> *const c_char;
    fn wcscoll(one: *const u32, other: *const u32) -> c_int;
    fn wcsxfrm(to: *mut u32, from: *const u32, size: usize) -> usize;
}

/// The language that a category has, or `None` if the system refuses the category.
pub fn language(category: c_int) -> Option<String> {
    // SAFETY: without a name, this only asks. The text stays until the next call.
    unsafe { text_at(setlocale(category, ptr::null())) }
}

/// Chooses the language of a category, or returns `None` if the system doesn't have it.
pub fn choose(category: c_int, name: &CStr) -> Option<String> {
    // SAFETY: the name ends with a zero, and the text that comes back stays until the next call.
    unsafe { text_at(setlocale(category, name.as_ptr())) }
}

/// A text of the chosen language, such as the name of a day.
pub fn item(number: c_int) -> Vec<u8> {
    // SAFETY: the system has an empty text for numbers that it doesn't know.
    unsafe { CStr::from_ptr(nl_langinfo(number)) }.to_bytes().to_vec()
}

/// One of the texts for numbers and money.
pub fn text_for_numbers(place: usize) -> Vec<u8> {
    // SAFETY: each of them ends with a zero.
    unsafe { CStr::from_ptr(localeconv().texts[place]) }.to_bytes().to_vec()
}

/// One of the numbers that say where the signs and the currency go.
pub fn number_for_money(place: usize) -> i64 {
    localeconv().numbers[place] as i64
}

/// The letters of a text, with a zero after them.
fn wide(text: &str) -> Vec<u32> {
    text.chars().map(u32::from).chain([0]).collect()
}

/// Compares two texts by the rules of the chosen language.
pub fn compare(one: &str, other: &str) -> i64 {
    let (one, other) = (wide(one), wide(other));
    // SAFETY: both end with a zero.
    unsafe { wcscoll(one.as_ptr(), other.as_ptr()) }.into()
}

/// Numbers that compare as a text does by the rules of the chosen language.
pub fn key(text: &str) -> Vec<u32> {
    let from = wide(text);
    let mut to = vec![0; from.len()];
    loop {
        // SAFETY: the text ends with a zero, and the size is the one of `to`.
        let size = unsafe { wcsxfrm(to.as_mut_ptr(), from.as_ptr(), to.len()) };
        if size < to.len() {
            to.truncate(size);
            return to;
        }
        to.resize(size + 1, 0);
    }
}
