//! What the system keeps in records of its own: terminals, limits, times, signals and users.
//!
//! The library knows what the bytes of a record mean. A call that fails returns none, and
//! [`crate::calls::last_failure`] says why.

use crate::calls::{clear_failure, noted};
use crate::lists::List;
use crate::objects::Ref;
use crate::os::logs;
use crate::os::records::{self, LARGEST};
use crate::text::{self, Text};
use crate::{Context, bytes};
use alloc::ffi::CString;
use core::ffi::c_int;

/// Reads a record, or changes something with the one in `data`. Some return the old one. The result
/// is longer than the record.
pub fn record(cx: &mut Context, what: i64, first: i64, second: i64, data: List) -> Ref {
    let data = data.bytes(cx);
    let mut own = data.to_vec();
    own.resize(data.len().max(LARGEST), 0);
    let result = records::with_record(what, first as c_int, second, &mut own);
    clear_failure();
    let all = if noted(result.into()) < 0 { &[][..] } else { &own };
    bytes::new(cx, all.len(), |to| to.copy_from_slice(all))
}

/// Something with a file that takes one number.
pub fn control(_: &mut Context, is_device: i64, file: i64, what: i64, argument: i64) -> i64 {
    noted(records::control(is_device != 0, file as c_int, what, argument).into())
}

/// A user by name or by number, or all of them on a line each. Then the same for groups.
pub fn someone(cx: &mut Context, what: i64, name: Text, number: i64) -> Ref {
    let name = CString::new(name.str()).unwrap_or_default();
    let number = number as u32;
    let found = match what {
        0 => records::user_with_name(&name),
        1 => records::user_with_number(number),
        2 => records::all_users().join("\n"),
        3 => records::group_with_name(&name),
        4 => records::group_with_number(number),
        _ => records::all_groups().join("\n"),
    };
    text::new(cx, &[&found])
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
