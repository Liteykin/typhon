//! What the modules `os`, `time` and `random` need from the system.

use crate::files::Problem;
use crate::objects::Ref;
use crate::os::{self, Date, Details};
use crate::text::{self, Text};
use crate::texts::quoted;
use crate::{Context, calls};
use alloc::{ffi::CString, format, string::String, vec, vec::Vec};
use core::ffi::{CStr, c_int};

/// The nanoseconds of a clock: the time of day, one that never goes back, the processor time of the
/// program, or that of its thread.
pub fn time_of(_: &mut Context, clock: i64) -> i64 {
    os::time_of(clock as usize)
}

/// Returns 1 if the program has to look at a signal first, or else 0.
pub fn sleep(_: &mut Context, nanoseconds: i64) -> i64 {
    os::sleep(nanoseconds).into()
}

/// How many seconds the local time zone is ahead of UTC at a moment.
pub fn time_offset(_: &mut Context, seconds: i64) -> i64 {
    Date::at(seconds, true).offset()
}

/// Whether the clocks of the local time zone are ahead of the rest of the year at a moment.
pub fn time_is_summer(_: &mut Context, seconds: i64) -> i64 {
    Date::at(seconds, true).is_summer().into()
}

/// The moment when the clocks of the local time zone show what those of UTC do after `seconds`.
pub fn time_back(_: &mut Context, seconds: i64, is_summer: i64) -> i64 {
    Date::back(seconds, is_summer)
}

/// Sets the local time zone to the name after a `=`, or to the one of the system.
#[cfg(unix)]
pub fn set_zone(_: &mut Context, zone: Text) {
    os::set_zone(zone.str().strip_prefix('=').and_then(|name| CString::new(name).ok()).as_deref());
}

/// A date and a time in the given format.
pub fn time_text(cx: &mut Context, format: Text, seconds: i64, is_local: i64) -> Ref {
    let date = Date::at(seconds, is_local != 0);
    let mut out = vec![];
    for (index, part) in format.str().split('\0').enumerate() {
        out.extend((index > 0).then_some(0));
        let part = CString::new(part).expect("it was split there");
        let most = 256 * part.count_bytes();
        let mut size = 256;
        while size <= 2 * most {
            let mut more = vec![0; size];
            let count = date.write(&mut more, &part);
            if count > 0 {
                out.extend(&more[..count]);
                break;
            }
            // There is too little room, or the result is empty.
            size *= 2;
        }
    }
    text::new(cx, &[&String::from_utf8_lossy(&out)])
}

/// The number of bytes to copy at once.
const CHUNK: usize = 1 << 16;

/// A path for a function of the system, or `None` after a failure.
fn path_of(cx: &mut Context, path: Text, function: &str, name: &str) -> Option<CString> {
    let wrong = || Problem::value(format!("{function}: embedded null character in {name}"));
    CString::new(path.str()).map_err(|_| cx.fail_as::<()>(wrong())).ok()
}

/// Fails with the last error of the system, for a path. The library can ask for its number too.
#[cold]
fn fail_at<T: Default>(cx: &mut Context, path: Text) -> T {
    calls::noted(-1);
    let shown = quoted(cx, path);
    let problem = Problem::of_system(Some(&shown));
    cx.fail_as(problem)
}

/// Several texts as one, separated by zeros.
fn joined(cx: &mut Context, all: &[Vec<u8>]) -> Ref {
    let all = all.join(&0);
    text::new(cx, &[&String::from_utf8_lossy(&all)])
}

pub fn here(cx: &mut Context) -> Ref {
    let Some(found) = os::folder_here() else {
        cx.fail_as::<()>(Problem::of_system(None));
        return text::empty();
    };
    text::new(cx, &[&found])
}

/// Does something with a path: changes to it, makes a folder, removes a folder or a file, sets its
/// times to the current time, creates a file if there is none, creates a new one, sets its
/// permissions, or makes a pipe with a name.
pub fn change(cx: &mut Context, path: Text, what: i64, mode: i64) {
    let function =
        ["chdir", "mkdir", "rmdir", "remove", "unlink", "utime", "open", "open", "chmod", "mkfifo"][what as usize];
    let Some(name) = path_of(cx, path, function, "path") else { return };
    if os::again(|| do_to(&name, what, mode as c_int) as isize) < 0 {
        match what {
            // Python doesn't name the path here.
            9 => cx.fail_as(Problem::of_system(None)),
            _ => fail_at(cx, path),
        }
    }
}

fn do_to(name: &CStr, what: i64, mode: c_int) -> c_int {
    match what {
        0 => os::chdir(name.into()),
        1 => os::mkdir(name.into(), mode),
        2 => os::rmdir(name.into()),
        3 | 4 => os::unlink(name.into()),
        5 => os::set_times(name, None, mode == 0),
        6 | 7 => {
            let new = if what == 7 { os::ONLY_NEW } else { 0 };
            match os::open_file(name, os::WRITE_ONLY | os::CREATE | os::CLOSE_ON_EXEC | new, mode) {
                file @ 0.. => os::close(file),
                failed => failed,
            }
        }
        8 => os::chmod(name.into(), mode),
        #[cfg(unix)]
        9 => os::mkfifo(name.into(), mode),
        _ => unreachable!("the library knows these numbers"),
    }
}

/// Fails with the last error of the system, for two paths.
#[cold]
fn fail_between(cx: &mut Context, from: Text, to: Text) {
    let shown = format!("{} -> {}", quoted(cx, from), quoted(cx, to));
    let problem = Problem::of_system(Some(&shown));
    cx.fail_as(problem)
}

/// Moves a file, puts it in the place of another one, makes a symbolic or a hard link to it, or a
/// symbolic link to a folder. On Windows, the last one copies it with all that belongs to it.
pub fn move_file(cx: &mut Context, from: Text, to: Text, what: i64) {
    let function = ["rename", "replace", "symlink", "link", "symlink", "copyfile"][what as usize];
    let Some(old) = path_of(cx, from, function, "src") else { return };
    let Some(new) = path_of(cx, to, function, "dst") else { return };
    let (old, new) = (old.as_c_str().into(), new.as_c_str().into());
    let result = match what {
        0 => os::rename(old, new),
        1 => os::replace(old, new),
        3 => os::link(old, new),
        #[cfg(windows)]
        5 => os::copy(old, new),
        _ => os::symlink(old, new, what == 4),
    };
    if result < 0 {
        match what {
            // Python doesn't name the paths here.
            5 => cx.fail_as(Problem::of_system(None)),
            _ => fail_between(cx, from, to),
        }
    }
}

/// The target of a symbolic link.
pub fn link_target(cx: &mut Context, path: Text) -> Ref {
    let Some(name) = path_of(cx, path, "readlink", "path") else { return text::empty() };
    let Some(target) = os::target_of(&name) else {
        fail_at::<()>(cx, path);
        return text::empty();
    };
    // On Windows, a file can also lead elsewhere in a way of its own. Its target is empty here.
    if target.is_empty() {
        cx.fail_as::<()>(Problem::value("not a symbolic link"));
    }
    text::new(cx, &[&String::from_utf8_lossy(&target)])
}

/// A path that Windows makes from another one, or nothing after a failure.
#[cfg(windows)]
pub fn whole(cx: &mut Context, path: Text, what: i64) -> Ref {
    let found = CString::new(path.str()).map(|name| calls::noted_text(os::whole(&name, what)));
    text::new(cx, &[&found.unwrap_or_default()])
}

/// Whether the program may access a file in this way.
pub fn access_to(cx: &mut Context, path: Text, mode: i64) -> bool {
    path_of(cx, path, "access", "path").is_some_and(|name| os::access(name.as_c_str().into(), mode as c_int) == 0)
}

/// Sets when a file was last read and changed, in nanoseconds, or the link itself if `follows` is 0.
pub fn set_times(cx: &mut Context, path: Text, read: i64, changed: i64, follows: i64) {
    let Some(name) = path_of(cx, path, "utime", "path") else { return };
    if os::set_times(&name, Some(&[read.into(), changed.into()]), follows != 0) < 0 {
        fail_at(cx, path)
    }
}

/// Sets the user and the group of a file, or of the link itself if `follows` is 0. A number of -1
/// leaves one as it is.
#[cfg(unix)]
pub fn set_owner(cx: &mut Context, path: Text, user: i64, group: i64, follows: i64) {
    let function = if follows != 0 { "chown" } else { "lchown" };
    let Some(name) = path_of(cx, path, function, "path") else { return };
    let set = if follows != 0 { os::chown } else { os::lchown };
    if set(name.as_c_str().into(), user as u32, group as u32) < 0 {
        fail_at(cx, path)
    }
}

/// Copies the contents of a file to another one, which can exist already.
pub fn copy_file(cx: &mut Context, from: Text, to: Text) {
    let Some(old) = path_of(cx, from, "open", "path") else { return };
    let Some(new) = path_of(cx, to, "open", "path") else { return };
    let source = os::open_file(&old, os::CLOSE_ON_EXEC, 0);
    if source < 0 {
        return fail_at(cx, from);
    }
    copy_to(cx, source, &new, from, to);
    os::close(source);
}

/// The same for an open file.
fn copy_to(cx: &mut Context, source: c_int, name: &CStr, from: Text, to: Text) {
    let mut part = vec![];
    let mut count = os::read_more(source, &mut part, CHUNK, os::read_to);
    if count < 0 {
        // The source is a folder.
        return fail_at(cx, from);
    }
    let flags = os::WRITE_ONLY | os::CREATE | os::TRUNCATE | os::CLOSE_ON_EXEC;
    let target = os::open_file(name, flags, 0o666);
    if target < 0 {
        return fail_at(cx, to);
    }
    while count > 0 && os::write_all(target, &part) {
        part.clear();
        count = os::read_more(source, &mut part, CHUNK, os::read_to);
    }
    // After a failure, the last part wasn't written.
    if count != 0 {
        fail_between(cx, from, to);
    }
    os::close(target);
}

/// The names in a folder, in the order of the system. With `kinds`, each one has a letter in front:
/// for a folder, a link, anything else, or an unknown kind.
pub fn names(cx: &mut Context, path: Text, kinds: i64) -> Ref {
    let function = if kinds == 0 { "listdir" } else { "scandir" };
    let Some(name) = path_of(cx, path, function, "path") else { return text::empty() };
    let Some(entries) = os::entries(&name) else {
        fail_at::<()>(cx, path);
        return text::empty();
    };
    let mut all = vec![];
    for (kind, name) in entries {
        if !matches!(&name[..], b"." | b"..") {
            let kind = match kind {
                4 => b'd',
                10 => b'l',
                0 => b'?',
                _ => b'f',
            };
            all.push([&[kind][..(kinds != 0) as usize], &name].concat());
        }
    }
    joined(cx, &all)
}

/// A detail of a file: its type, its size, when it was changed, the type of the link itself if it
/// is one, when it was read, or when anything about it was changed. The type is 0 if there is no
/// file.
pub fn detail(cx: &mut Context, path: Text, what: i64) -> i64 {
    const OF_LINK: i64 = 3;
    const IS_JUNCTION: i64 = 5;
    let is_type = matches!(what, 0 | OF_LINK | IS_JUNCTION);
    if is_type && path.str().contains('\0') {
        return 0;
    }
    let Some(name) = path_of(cx, path, "stat", "path") else { return 0 };
    if what == IS_JUNCTION {
        return os::is_junction(&name).into();
    }
    let Some(details) = Details::of(&name, what != OF_LINK) else {
        return if is_type { 0 } else { fail_at(cx, path) };
    };
    let ([kind, .., size], [read, changed, noted]) = (details.numbers(), details.times());
    match what {
        0 | OF_LINK => kind as i64 & 0o170000,
        1 => size as i64,
        2 => changed,
        4 => read,
        _ => noted,
    }
}

/// The type and the permissions of a file, its number and the one of its disk, the number of its
/// names, its user and its group, its size, and three times in nanoseconds.
pub fn details(cx: &mut Context, path: Text, follows: i64) -> Ref {
    let function = if follows != 0 { "stat" } else { "lstat" };
    let Some(name) = path_of(cx, path, function, "path") else { return text::empty() };
    let Some(details) = Details::of(&name, follows != 0) else {
        fail_at::<()>(cx, path);
        return text::empty();
    };
    shown(cx, &details)
}

/// The same for an open file.
pub fn details_of_open(cx: &mut Context, file: i64) -> Ref {
    let Some(details) = Details::of_open(file as c_int) else {
        cx.fail_as::<()>(Problem::of_system(None));
        return text::empty();
    };
    shown(cx, &details)
}

fn shown(cx: &mut Context, details: &Details) -> Ref {
    let mut out = String::new();
    details.numbers().iter().for_each(|number| out += &format!("{number} "));
    details.times().iter().for_each(|time| out += &format!("{time} "));
    text::new(cx, &[out.trim_end()])
}

/// All variables of the environment, as `name=value`.
pub fn variables(cx: &mut Context) -> Ref {
    joined(cx, &os::variables())
}

pub fn terminal(cx: &mut Context, file: i64) -> i64 {
    match os::size_of_terminal(file as c_int) {
        Some([lines, columns]) => i64::from(lines) << 16 | i64::from(columns),
        None => cx.fail_as(Problem::of_system(None)),
    }
}

pub fn process(_: &mut Context) -> i64 {
    os::process()
}

pub fn processors(_: &mut Context) -> i64 {
    os::processors()
}

/// A number that can't be predicted.
pub fn random(_: &mut Context) -> i64 {
    os::random() as i64
}

/// Sets how many digits an int can have as a text, unless `most` is -1. Zero stands for any number.
/// Returns what it was.
pub fn digits(cx: &mut Context, most: i64) -> i64 {
    let before = if cx.digits == usize::MAX { 0 } else { cx.most_digits() as i64 };
    if let Ok(most) = usize::try_from(most) {
        cx.digits = if most == 0 { usize::MAX } else { most };
    }
    before
}
