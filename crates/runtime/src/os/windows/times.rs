//! Clocks, dates and waiting.

use super::*;

/// A moment, or a length of time, in nanoseconds.
pub struct Moment(i64);

impl From<i64> for Moment {
    fn from(nanoseconds: i64) -> Moment {
        Moment(nanoseconds)
    }
}

/// The system counts steps of this many nanoseconds.
const TICK: i64 = 100;
/// The steps in a second.
const SECOND: i64 = 10_000_000;
/// The steps from where the system starts to count, in the year 1601, to the start of 1970.
const BEFORE: i64 = 11_644_473_600 * SECOND;

impl Moment {
    /// The same for the system.
    pub fn ticks(&self) -> i64 {
        self.0.div_euclid(TICK) + BEFORE
    }
}

/// The nanoseconds after the start of 1970 for a moment of the system.
pub fn nanoseconds_of(ticks: i64) -> i64 {
    (ticks - BEFORE).wrapping_mul(TICK)
}

/// A date and a time of day, as the system writes them.
#[repr(C)]
#[derive(Default)]
struct Parts {
    year: u16,
    month: u16,
    week_day: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

/// The same in C. The years are counted from 1900, and the months and the days of a year from 0.
#[repr(C)]
#[derive(Default)]
struct Time {
    second: c_int,
    minute: c_int,
    hour: c_int,
    day: c_int,
    month: c_int,
    year: c_int,
    week_day: c_int,
    year_day: c_int,
    is_summer: c_int,
}

/// The local time zone, whose names have up to 32 letters.
#[repr(C)]
#[derive(Default)]
struct Zone {
    bias: c_int,
    winter: [u16; 32],
    winter_start: Parts,
    winter_bias: c_int,
    summer: [u16; 32],
    summer_start: Parts,
    summer_bias: c_int,
}

#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" {
    safe fn GetTimeZoneInformation(zone: &mut Zone) -> u32;
    safe fn GetSystemTimePreciseAsFileTime(ticks: &mut i64);
    safe fn QueryPerformanceCounter(count: &mut i64) -> c_int;
    safe fn QueryPerformanceFrequency(count: &mut i64) -> c_int;
    safe fn GetCurrentThread() -> Handle;
    safe fn GetProcessTimes(process: Handle, start: &mut i64, end: &mut i64, system: &mut i64, own: &mut i64) -> c_int;
    safe fn GetThreadTimes(thread: Handle, start: &mut i64, end: &mut i64, system: &mut i64, own: &mut i64) -> c_int;
    safe fn FileTimeToSystemTime(ticks: &i64, parts: &mut Parts) -> c_int;
    safe fn SystemTimeToTzSpecificLocalTime(zone: Option<&c_void>, from: &Parts, to: &mut Parts) -> c_int;
    fn CreateWaitableTimerExW(security: *const c_void, name: *const u16, flags: u32, access: u32) -> Handle;
    fn SetWaitableTimer(
        timer: Handle,
        due: &i64,
        period: c_int,
        function: *const c_void,
        argument: *const c_void,
        wakes: c_int,
    ) -> c_int;
    fn WaitForMultipleObjects(count: u32, all: *const Handle, needs_all: c_int, milliseconds: u32) -> u32;
}

#[link(name = "ucrtbase", kind = "raw-dylib")]
unsafe extern "C" {
    safe fn _tzset();
    safe fn _get_timezone(seconds: &mut c_int) -> c_int;
    safe fn _get_daylight(hours: &mut c_int) -> c_int;
    safe fn _localtime64_s(time: &mut Time, seconds: &i64) -> c_int;
    safe fn _mktime64(time: &mut Time) -> i64;
    fn wcsftime(to: *mut u16, size: usize, format: Start, time: &Time) -> usize;
}

/// The names of the local time zone in winter and in summer, the seconds it is behind UTC in winter,
/// and whether it has a summer time.
pub fn zone() -> String {
    let (mut zone, mut behind, mut has_summer) = (Zone::default(), 0, 0);
    _tzset();
    GetTimeZoneInformation(&mut zone);
    _get_timezone(&mut behind);
    _get_daylight(&mut has_summer);
    format!("{}\0{}\0{behind}\0{has_summer}", until_zero(&zone.winter), until_zero(&zone.summer))
}

/// The nanoseconds of a clock: the time of day, one that never goes back, the processor time of the
/// program, or that of its thread.
pub fn time_of(clock: usize) -> i64 {
    let (mut start, mut end, mut system, mut own) = (0, 0, 0, 0);
    match clock {
        0 => {
            GetSystemTimePreciseAsFileTime(&mut start);
            return nanoseconds_of(start);
        }
        1 => {
            let (mut count, mut each_second) = (0, 1);
            QueryPerformanceCounter(&mut count);
            QueryPerformanceFrequency(&mut each_second);
            return (i128::from(count) * 1_000_000_000 / i128::from(each_second)) as i64;
        }
        2 => GetProcessTimes(GetCurrentProcess(), &mut start, &mut end, &mut system, &mut own),
        _ => GetThreadTimes(GetCurrentThread(), &mut start, &mut end, &mut system, &mut own),
    };
    (system + own) * TICK
}

/// Waits this long, or until the program has to look at a signal. Returns whether there is one.
pub fn sleep(nanoseconds: i64) -> bool {
    const EXACT: u32 = 2;
    const ALL_ACCESS: u32 = 0x1F_0003;
    const FOREVER: u32 = u32::MAX;
    let signal = triggers::next_signal();
    if signals::has_come() {
        return true;
    }
    // A negative number is a length of time.
    let due = -(nanoseconds.max(0) as u64).div_ceil(TICK as u64).cast_signed();
    // SAFETY: the timer needs neither a name nor a function, and both handles live until the end.
    unsafe {
        let timer = Open(CreateWaitableTimerExW(null(), null(), EXACT, ALL_ACCESS));
        assert!(!timer.0.is_null(), "the system has timers");
        SetWaitableTimer(timer.0, &due, 0, null(), null(), 0);
        WaitForMultipleObjects(2, [timer.0, signal].as_ptr(), 0, FOREVER);
    }
    signals::has_come()
}

/// A date and a time of day.
pub struct Date {
    time: Time,
    /// The seconds after the start of 1970, in UTC.
    moment: i64,
}

/// The days from the start of 1970 to a date.
fn days_to(year: i64, month: i64, day: i64) -> i64 {
    // A year starts with March here, so that a leap day is the last one.
    let (year, month) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let leaps = year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);
    year * 365 + leaps + (month * 153 + 2) / 5 + day - 719_469
}

impl Time {
    /// The date and the time of day this many seconds after the start of 1970.
    fn after(seconds: i64) -> Time {
        let (days, rest) = (seconds.div_euclid(86400), seconds.rem_euclid(86400));
        // 400 years always have as many days, so this is the right year or one next to it.
        let mut year = 1970 + days * 400 / 146_097;
        while days_to(year, 1, 1) > days {
            year -= 1;
        }
        while days_to(year + 1, 1, 1) <= days {
            year += 1;
        }
        let month = (1..=12).rfind(|month| days_to(year, *month, 1) <= days).expect("the year has started");
        Time {
            second: (rest % 60) as c_int,
            minute: (rest / 60 % 60) as c_int,
            hour: (rest / 3600) as c_int,
            day: (days - days_to(year, month, 1) + 1) as c_int,
            month: month as c_int - 1,
            year: (year - 1900) as c_int,
            week_day: (days + 4).rem_euclid(7) as c_int,
            year_day: (days - days_to(year, 1, 1)) as c_int,
            is_summer: 0,
        }
    }

    /// The seconds after the start of 1970, for clocks that show the same as those of UTC.
    fn seconds(&self) -> i64 {
        let Time { second, minute, hour, day, month, year, .. } = *self;
        let days = days_to(i64::from(year) + 1900, i64::from(month) + 1, day.into());
        days * 86400 + i64::from(hour * 3600 + minute * 60 + second)
    }
}

/// What the clocks of the local time zone show, also before the start of 1970, which is where the
/// C library begins.
fn local_after(seconds: i64) -> Option<Time> {
    let (mut time, mut parts, mut local) = (Time::default(), Parts::default(), Parts::default());
    if seconds >= 0 {
        return (_localtime64_s(&mut time, &seconds) == 0).then_some(time);
    }
    let ticks = seconds.saturating_mul(SECOND).saturating_add(BEFORE);
    let is_known =
        FileTimeToSystemTime(&ticks, &mut parts) != 0 && SystemTimeToTzSpecificLocalTime(None, &parts, &mut local) != 0;
    is_known.then(|| {
        let days = days_to(local.year.into(), local.month.into(), local.day.into());
        let rest = i64::from(local.hour) * 3600 + i64::from(local.minute) * 60 + i64::from(local.second);
        Time { is_summer: -1, ..Time::after(days * 86400 + rest) }
    })
}

impl Date {
    /// The date this many seconds after the start of 1970, in UTC or in the local time zone.
    pub fn at(seconds: i64, is_local: bool) -> Date {
        let local = if is_local { local_after(seconds) } else { None };
        Date { time: local.unwrap_or_else(|| Time::after(seconds)), moment: seconds }
    }

    /// The seconds after the start of 1970 for what the clocks of the local time zone show, where
    /// they show the same as those of UTC do after `seconds`. `is_summer` says whether they are
    /// ahead of the rest of the year, and is negative if nobody knows.
    pub fn back(seconds: i64, is_summer: i64) -> i64 {
        let mut date = Date::at(seconds, false);
        date.time.is_summer = is_summer as c_int;
        _mktime64(&mut date.time)
    }

    /// Whether the clocks are ahead of the rest of the year.
    pub fn is_summer(&self) -> bool {
        self.time.is_summer > 0
    }

    /// How many seconds it is ahead of UTC.
    pub fn offset(&self) -> i64 {
        self.time.seconds() - self.moment
    }

    /// Writes it in the given format. Returns the number of bytes, or 0 if there is too little
    /// room.
    pub fn write(&self, to: &mut [u8], format: &CStr) -> usize {
        let mut wide = vec![0u16; to.len()];
        // SAFETY: the pointer and the size describe `wide`.
        let size = unsafe { wcsftime(wide.as_mut_ptr(), wide.len(), Path::from(format).start(), &self.time) };
        let text = String::from_utf16_lossy(&wide[..size]);
        let Some(room) = to.get_mut(..text.len()) else { return 0 };
        room.copy_from_slice(text.as_bytes());
        text.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_are_counted_from_1970() {
        assert_eq!([days_to(1970, 1, 1), days_to(2000, 3, 1), days_to(1601, 1, 1)], [0, 11017, -134_774]);
        let date = Date::at(951_782_400, false);
        assert_eq!([date.time.year, date.time.month, date.time.day, date.time.year_day], [100, 1, 29, 59]);
        assert_eq!(date.offset(), 0);
        for seconds in [-62_135_596_800, -1, 0, 1_709_251_199, 253_402_300_799] {
            assert_eq!(Time::after(seconds).seconds(), seconds);
        }
    }
}
