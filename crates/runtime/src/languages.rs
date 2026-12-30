//! The languages of the system: their names, their texts, and the order of letters in them.

use crate::Context;
use crate::objects::Ref;
use crate::os::{self, languages};
use crate::text::{self, Text};
use alloc::{ffi::CString, string::String, vec, vec::Vec};
use typhon_abi::Failure;

/// Asks for a text. An empty one says that there is none.
///
/// The first number says what for: 0 for the language of a category, 1 to choose it, 2 for an item
/// of the language, 3 for a text about numbers and money, and 4 for a text that compares like the
/// given one. 5 sets a variable of the environment, such as `LANG=C`, or takes away `LANG`.
pub fn text_of(cx: &mut Context, what: i64, number: i64, name: Text) -> Ref {
    let small = number as i32;
    let bytes = match what {
        0 => languages::language(small).unwrap_or_default().into_bytes(),
        1 => {
            let name = CString::new(name.str()).unwrap_or_default();
            languages::choose(small, &name).unwrap_or_default().into_bytes()
        }
        2 => languages::item(small),
        3 => languages::text_for_numbers(number as usize),
        5 => {
            let (name, value) =
                name.str().split_once('=').map_or((name.str(), None), |(name, value)| (name, Some(value)));
            let value = value.and_then(|value| CString::new(value).ok());
            os::set_variable(&CString::new(name).unwrap_or_default(), value.as_deref());
            vec![]
        }
        _ => {
            let letters: Option<Vec<char>> = languages::key(name.str()).into_iter().map(char::from_u32).collect();
            letters.map(String::from_iter).map(String::into_bytes).unwrap_or_else(|| vec![0xff])
        }
    };
    match String::from_utf8(bytes) {
        Ok(found) => text::new(cx, &[&found]),
        Err(_) => {
            cx.fail_with(Failure::NotYet, "a locale whose texts aren't UTF-8 is not supported yet".into());
            text::new(cx, &[])
        }
    }
}

/// Where the signs and the currency go, for a place from 0 on, or how two texts compare.
pub fn number_of(_cx: &mut Context, place: i64, one: Text, other: Text) -> i64 {
    match usize::try_from(place) {
        Ok(place) => languages::number_for_money(place),
        Err(_) => languages::compare(one.str(), other.str()),
    }
}
