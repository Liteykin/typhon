//! Which pipes are ready.

use super::*;

/// How much a program writes at once if it doesn't want to wait.
const PART: u32 = 512;

/// What the system knows about a pipe. The most important facts are how much room there is, and
/// what state it is in.
type Facts = [u32; 10];

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    fn PeekNamedPipe(
        pipe: Handle,
        to: *mut u8,
        size: u32,
        read: *mut u32,
        available: &mut u32,
        left: *mut u32,
    ) -> c_int;
    fn SetNamedPipeHandleState(pipe: Handle, mode: &u32, most: *const u32, time: *const u32) -> c_int;
}

#[link(name = "ntdll", kind = "raw-dylib")]
unsafe extern "system" {
    fn NtQueryInformationFile(file: Handle, status: &mut [usize; 2], to: &mut Facts, size: u32, what: u32) -> i32;
}

/// Whether there is something to read, or nothing will come any more. What isn't a pipe is always
/// ready.
fn can_read(pipe: Handle) -> bool {
    let mut available = 0;
    // SAFETY: this only asks for the size.
    let is_open = unsafe { PeekNamedPipe(pipe, null_mut(), 0, null_mut(), &mut available, null_mut()) } != 0;
    !is_open || available > 0
}

/// Whether there is room for a part, or nobody reads any more. After this, a write to the pipe
/// fails instead of waiting for room.
fn can_write(pipe: Handle) -> bool {
    const NEVER_WAITS: u32 = 1;
    const ABOUT_THIS_PIPE: u32 = 24;
    const CONNECTED: u32 = 3;
    // SAFETY: only the mode changes.
    unsafe { SetNamedPipeHandleState(pipe, &NEVER_WAITS, null(), null()) };
    let mut facts = Facts::default();
    let size = size_of::<Facts>() as u32;
    // SAFETY: the size is that of `facts`.
    let failure = unsafe { NtQueryInformationFile(pipe, &mut [0; 2], &mut facts, size, ABOUT_THIS_PIPE) };
    failure < 0 || facts[7] >= PART || facts[8] != CONNECTED
}

/// Waits until something can be done with one of these pipes. Each comes with what to wait for: 1
/// to read, and 4 to write. The result has what can be done with each.
///
/// The system can't wait for more than one of them, so this looks again and again, but less often
/// the longer nothing happens.
pub fn poll(pipes: &[[i32; 2]], milliseconds: i64) -> Option<Vec<i16>> {
    const READS: i32 = 1;
    const WRITES: i32 = 4;
    const MILLISECOND: i64 = 1_000_000;
    let known: Vec<_> = pipes.iter().map(|&[pipe, what]| (handle_of(pipe), what)).collect();
    let open: Vec<_> = known.iter().filter(|pipe| pipe.0.is_some()).collect();
    if milliseconds < 0
        && let [(_, READS)] = open[..]
    {
        // To read from the only one can wait just as well.
        return Some(known.iter().map(|pipe| pipe.0.is_some().into()).collect());
    }
    let end = time_of(1).saturating_add(milliseconds.saturating_mul(MILLISECOND));
    let mut pause = 0;
    loop {
        let answer = |&(pipe, what): &(Option<Handle>, i32)| match (pipe, what) {
            (None, _) => 0,
            // A program that waits for more than there is room for looks as if there were no room.
            (Some(pipe), WRITES) if can_write(pipe) || pause > 0 => WRITES as i16,
            (Some(_), WRITES) => 0,
            (Some(pipe), _) => can_read(pipe).into(),
        };
        let answers: Vec<i16> = known.iter().map(answer).collect();
        if answers.iter().any(|&answer| answer != 0) || milliseconds >= 0 && time_of(1) >= end {
            return Some(answers);
        }
        pause = (pause * 3 / 2).clamp(MILLISECOND / 5, 10 * MILLISECOND);
        if sleep(if milliseconds < 0 { pause } else { pause.min(end - time_of(1)) }) {
            fail_with(INTERRUPTED);
            return None;
        }
    }
}
