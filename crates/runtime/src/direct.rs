//! What `os` only has on Unix, which the system gets almost as it is.

use crate::calls::{clear_failure, noted};
use crate::lists::List;
use crate::objects::Ref;
use crate::os::{direct, processes, triggers};
use crate::text::Text;
use crate::{Context, bytes};
use alloc::{ffi::CString, vec};

/// Something that says how it went with a number.
#[expect(clippy::too_many_arguments)]
pub fn act(cx: &mut Context, what: i64, text: Text, data: List, a: i64, b: i64, c: i64, d: i64) -> i64 {
    // The library has refused any other text.
    let text = CString::new(text.str()).unwrap_or_default();
    noted(direct::act(what, &text, data.bytes(cx), [a, b, c, d]))
}

/// The bytes of something that `os` asks for. They are empty after a failure, and sometimes also
/// without one.
pub fn ask(cx: &mut Context, what: i64, text: Text, a: i64, b: i64, c: i64) -> Ref {
    let text = CString::new(text.str()).unwrap_or_default();
    let found = direct::ask(what, &text, [a, b, c]);
    clear_failure();
    let all = found.unwrap_or_else(|| {
        noted(-1);
        vec![]
    });
    bytes::new(cx, all.len(), |to| to.copy_from_slice(&all))
}

/// Turns the process into another program. The texts are those of [`crate::processes::start`].
/// Returns why that failed.
pub fn replace(_: &mut Context, paths: Text, arguments: Text, environment: Text) -> i64 {
    // The new program ignores them too, as in Python.
    triggers::ignore_broken_pipes(true);
    let environment = processes::environment_of(environment.str().strip_prefix('='));
    direct::become_program(&processes::texts(paths.str()), &processes::texts(arguments.str()), &environment).into()
}
