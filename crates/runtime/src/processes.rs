//! Programs that this one starts, and files that it waits for.

use crate::Context;
use crate::calls::{clear_failure, noted};
use crate::objects::Ref;
use crate::os::{events, processes};
use crate::text::{self, Text};
use alloc::{format, string::String, vec::Vec};

/// Starts a program. Each kind of system knows what is in the texts and what the numbers mean, but
/// `folder` and `environment` always start with `=` if there is one.
///
/// Returns the number of the process. A number below 0 says what failed.
pub fn start(_: &mut Context, paths: Text, arguments: Text, folder: Text, environment: Text, numbers: Text) -> i64 {
    let numbers: Vec<i64> = numbers.str().split(' ').map(|part| part.parse().unwrap_or(-1)).collect();
    let [folder, environment] = [folder, environment].map(|text| text.str().strip_prefix('='));
    noted(processes::start(paths.str(), arguments.str(), folder, environment, &numbers))
}

/// Waits until something can be done with one of these files. The text has a number for each and
/// one for what to wait for, and the result has what can be done with each.
pub fn wait_for(cx: &mut Context, files: Text, milliseconds: i64) -> Ref {
    let numbers: Vec<i32> = files.str().split_whitespace().filter_map(|number| number.parse().ok()).collect();
    let answers = events::poll(numbers.as_chunks().0, milliseconds);
    clear_failure();
    let Some(answers) = answers else {
        noted(-1);
        return text::empty();
    };
    let answers: Vec<String> = answers.iter().map(|answer| format!("{answer}")).collect();
    text::new(cx, &[&answers.join(" ")])
}
