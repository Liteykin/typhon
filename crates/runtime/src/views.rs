//! How many `memoryview`s there are of a `bytearray`, which can't change its size until all of them
//! are gone. The rest is in `library/values.py`.

use crate::Context;
use crate::objects::Ref;

pub fn count(_: &mut Context, data: Ref, change: i64) -> i64 {
    data.count_views(change)
}

/// How many have a view. Whoever asks is one of them.
pub fn owners(_: &mut Context, view: Ref) -> i64 {
    view.owners() as i64
}
