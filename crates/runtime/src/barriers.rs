//! The functions that `typhon run` calls around code that `timeit` measures. In `typhon build`, the
//! same barriers take no time.

use crate::Context;
use crate::objects::Ref;

pub fn keep_int(_: &mut Context, _: i64) {}

pub fn keep_float(_: &mut Context, _: f64) {}

pub fn keep_object(_: &mut Context, _: Ref) {}

pub fn hide_int(_: &mut Context, value: i64) -> i64 {
    value
}

pub fn hide_float(_: &mut Context, value: f64) -> f64 {
    value
}
