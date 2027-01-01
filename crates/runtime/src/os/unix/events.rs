//! Which files are ready: `poll`, `select`, and the queue that each system has for many of them.

#[cfg(target_os = "macos")]
use crate::late::late;
use alloc::{vec, vec::Vec};
use core::ffi::{c_int, c_ulong};

/// Something to read has come.
const READ: i64 = 1;
/// There is room to write.
const WRITE: i64 = 2;

#[cfg(target_os = "macos")]
pub mod queue {
    use core::ptr;

    use super::*;

    #[derive(Clone, Copy)]
    #[repr(C)]
    struct Event {
        file: usize,
        kind: i16,
        flags: u16,
        details: u32,
        data: isize,
        own: usize,
    }

    const NOTHING: Event = Event { file: 0, kind: 0, flags: 0, details: 0, data: 0, own: 0 };
    /// The system's numbers for something to read and room to write.
    const KINDS: [(i64, i16); 2] = [(READ, -1), (WRITE, -2)];
    const ADD: u16 = 1;
    const DELETE: u16 = 2;

    late! {
        safe fn kqueue() -> c_int;
    }

    late! {
        fn kevent(
            queue: c_int,
            changes: *const Event,
            change_count: c_int,
            events: *mut Event,
            most: c_int,
            time: *const [i64; 2],
        ) -> c_int;
    }

    pub fn open() -> c_int {
        kqueue()
    }

    /// Changes what the queue looks at in a file.
    pub fn change(queue: c_int, file: c_int, before: i64, after: i64) -> c_int {
        for (event, kind) in KINDS {
            let flags = match (before & event != 0, after & event != 0) {
                (false, true) => ADD,
                (true, false) => DELETE,
                _ => continue,
            };
            let change = Event { file: file as usize, kind, flags, ..NOTHING };
            // SAFETY: there is one change and no room for events.
            if unsafe { kevent(queue, &raw const change, 1, ptr::null_mut(), 0, ptr::null()) } < 0 {
                return -1;
            }
        }
        0
    }

    /// The files that are ready, and for what. Waits as long as it takes if the time is negative.
    pub fn wait(queue: c_int, most: usize, nanoseconds: i64) -> Option<Vec<(i64, i64)>> {
        const SECOND: i64 = 1_000_000_000;
        let time = [nanoseconds / SECOND, nanoseconds % SECOND];
        let time: *const [i64; 2] = if nanoseconds < 0 { ptr::null() } else { &raw const time };
        let mut events = vec![NOTHING; most];
        // SAFETY: there is room for so many events, and the time is there for as long as the call.
        let count = unsafe { kevent(queue, ptr::null(), 0, events.as_mut_ptr(), most as c_int, time) };
        let event = |event: &Event| (event.file as i64, if event.kind == KINDS[0].1 { READ } else { WRITE });
        (count >= 0).then(|| events[..count as usize].iter().map(event).collect())
    }
}

#[cfg(target_os = "linux")]
pub mod queue {
    use super::*;

    #[derive(Clone, Copy)]
    #[cfg_attr(target_arch = "x86_64", repr(C, packed))]
    #[cfg_attr(not(target_arch = "x86_64"), repr(C))]
    struct Event {
        kinds: u32,
        file: u64,
    }

    /// The system's numbers for something to read and room to write.
    const IN: u32 = 1;
    const OUT: u32 = 4;
    const ADD: c_int = 1;
    const DELETE: c_int = 2;
    const CHANGE: c_int = 3;
    const CLOSE_ON_EXEC: c_int = 0o2000000;

    unsafe extern "C" {
        safe fn epoll_create1(flags: c_int) -> c_int;
        fn epoll_ctl(queue: c_int, what: c_int, file: c_int, event: *mut Event) -> c_int;
        fn epoll_wait(queue: c_int, events: *mut Event, most: c_int, milliseconds: c_int) -> c_int;
    }

    pub fn open() -> c_int {
        epoll_create1(CLOSE_ON_EXEC)
    }

    pub fn change(queue: c_int, file: c_int, before: i64, after: i64) -> c_int {
        let what = match (before, after) {
            (0, _) => ADD,
            (_, 0) => DELETE,
            _ => CHANGE,
        };
        let kinds = if after & READ != 0 { IN } else { 0 } | if after & WRITE != 0 { OUT } else { 0 };
        let mut event = Event { kinds, file: file as u64 };
        // SAFETY: the event is there for as long as the call.
        unsafe { epoll_ctl(queue, what, file, &raw mut event) }
    }

    /// The files that are ready, and for what. Waits as long as it takes if the time is negative.
    pub fn wait(queue: c_int, most: usize, nanoseconds: i64) -> Option<Vec<(i64, i64)>> {
        let time = if nanoseconds < 0 { -1 } else { (nanoseconds as u64).div_ceil(1_000_000) as i64 };
        let mut events = vec![Event { kinds: 0, file: 0 }; most];
        let time = time.min(c_int::MAX.into()) as c_int;
        // SAFETY: there is room for so many events.
        let count = unsafe { epoll_wait(queue, events.as_mut_ptr(), most as c_int, time) };
        // A failure or an end counts as both.
        let event = |&Event { kinds, file }: &Event| {
            (file as i64, if kinds & !IN != 0 { WRITE } else { 0 } | if kinds & !OUT != 0 { READ } else { 0 })
        };
        (count >= 0).then(|| events[..count as usize].iter().map(event).collect())
    }
}

/// What `poll` asks about a file, and the answer.
#[repr(C)]
struct Question {
    file: c_int,
    events: i16,
    answer: i16,
}

/// A set of files, with one bit for each.
type Files = [u32; 32];

unsafe extern "C" {
    #[link_name = "poll"]
    fn poll_all(all: *mut Question, count: c_ulong, milliseconds: c_int) -> c_int;
    #[link_name = "select"]
    safe fn select_from(
        end: c_int,
        reads: &mut Files,
        writes: &mut Files,
        others: &mut Files,
        time: Option<&mut [i64; 2]>,
    ) -> c_int;
}

/// Waits until something can be done with one of these files. Each comes with what to wait for, and
/// the result has what can be done with each.
pub fn poll(files: &[[i32; 2]], milliseconds: i64) -> Option<Vec<i16>> {
    let question = |&[file, events]: &[i32; 2]| Question { file, events: events as i16, answer: 0 };
    let mut all: Vec<Question> = files.iter().map(question).collect();
    let most = milliseconds.clamp(-1, i32::MAX.into()) as c_int;
    // SAFETY: the pointer and the count describe `all`.
    let count = unsafe { poll_all(all.as_mut_ptr(), all.len() as c_ulong, most) };
    (count >= 0).then(|| all.iter().map(|question| question.answer).collect())
}

/// The same with `select`: 1 to read, 2 to write and 4 for something special.
pub fn select(files: &[[i64; 2]], microseconds: i64) -> Option<Vec<(i64, i64)>> {
    const SECOND: i64 = 1_000_000;
    let mut sets: [Files; 3] = [[0; 32]; 3];
    let place = |file: i64| (file as usize / 32, 1 << (file % 32));
    let valid = || files.iter().filter(|part| (0..1024).contains(&part[0]));
    for &[file, wanted] in valid() {
        let (word, bit) = place(file);
        (0..3).filter(|set| wanted >> set & 1 != 0).for_each(|set: usize| sets[set][word] |= bit);
    }
    let end = valid().map(|part| part[0] + 1).max().unwrap_or(0) as c_int;
    // The second number is less than 32 bits need, and so right for them too.
    let mut time = [microseconds / SECOND, microseconds % SECOND];
    let [reads, writes, others] = &mut sets;
    if select_from(end, reads, writes, others, (microseconds >= 0).then_some(&mut time)) < 0 {
        return None;
    }
    let found = valid().map(|&[file, wanted]| {
        let (word, bit) = place(file);
        let is_ready = |&set: &usize| wanted >> set & 1 != 0 && sets[set][word] & bit != 0;
        (file, (0..3).filter(is_ready).map(|set| 1 << set).sum())
    });
    Some(found.collect())
}
