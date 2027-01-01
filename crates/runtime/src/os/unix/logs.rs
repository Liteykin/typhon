//! The log that the system keeps for all programs.

use super::Path;
use crate::late::late;
use alloc::{boxed::Box, ffi::CString};
use core::ffi::{CStr, c_char, c_int};

unsafe extern "C" {
    fn syslog(priority: c_int, format: Path, ...);
}

late! {
    pub safe fn closelog();
    pub safe fn setlogmask(mask: c_int) -> c_int;
}

late! {
    fn openlog(name: Path, options: c_int, facility: c_int);
}

/// Says how the messages after this begin. The system doesn't copy the name, so it stays forever.
pub fn open(name: CString, options: c_int, facility: c_int) {
    let name: &'static CStr = Box::leak(name.into_boxed_c_str());
    // SAFETY: nobody changes or frees the name.
    unsafe { openlog(name.into(), options, facility) }
}

pub fn write(priority: c_int, message: &CStr) {
    let message: *const c_char = message.as_ptr();
    // SAFETY: the format asks for one text, which ends with a zero.
    unsafe { syslog(priority, c"%s".into(), message) }
}
