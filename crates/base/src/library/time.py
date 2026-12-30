# Unix: CLOCK_BOOTTIME CLOCK_HIGHRES CLOCK_MONOTONIC CLOCK_MONOTONIC_RAW CLOCK_PROCESS_CPUTIME_ID CLOCK_PROF CLOCK_REALTIME CLOCK_THREAD_CPUTIME_ID CLOCK_UPTIME clock_getres clock_gettime clock_gettime_ns clock_settime clock_settime_ns tzset
# Later: struct_time.n_fields struct_time.n_sequence_fields struct_time.n_unnamed_fields
# macOS: CLOCK_MONOTONIC_RAW_APPROX CLOCK_UPTIME_RAW CLOCK_UPTIME_RAW_APPROX
# Linux: CLOCK_BOOTTIME CLOCK_TAI
# Nanoseconds of the day, since some point in the past, or used by the program or its thread.
import sys
from builtins.moments import _DAYS, _FORMATS, _HALVES, _MONTHS, _SHORT_DAYS, _SHORT_MONTHS
from builtins.moments import _check_day, _check_format, _check_moment, _day_with, _found_in, _is_longer, _number_of, _zones, struct_time
from builtins.system import SystemCall, _call, _failure, _wake
from math import floor
from builtins.environ import environ as _environ

def TimeOf(clock: int) -> int: ...
def TimeSleep(nanoseconds: int) -> int: ...
def TimeText(format: str, seconds: int, is_local: int) -> str: ...
def TimeBack(seconds: int, is_summer: int) -> int: ...
def TimeIsSummer(seconds: int) -> int: ...
def TimeOffset(seconds: int) -> int: ...
def TimeZone(zone: str) -> None: ...
def RefuseLater(allowed: bool, text: str) -> None: ...
def RefuseLarge(allowed: bool, text: str) -> None: ...
def RefuseValue(allowed: bool, text: str) -> None: ...

def time() -> float:
    return TimeOf(0) / 1e9

def time_ns() -> int:
    return TimeOf(0)

def monotonic() -> float:
    return TimeOf(1) / 1e9

def monotonic_ns() -> int:
    return TimeOf(1)

def perf_counter() -> float:
    return TimeOf(1) / 1e9

def perf_counter_ns() -> int:
    return TimeOf(1)

def process_time() -> float:
    return TimeOf(2) / 1e9

def process_time_ns() -> int:
    return TimeOf(2)

def thread_time() -> float:
    return TimeOf(3) / 1e9

def thread_time_ns() -> int:
    return TimeOf(3)

def sleep(seconds: int | float, /) -> None:
    exact = float(seconds)
    RefuseValue(exact == exact, "Invalid value NaN (not a number)")
    RefuseLarge(abs(exact) < 9223372036.854775, "timestamp out of range for C PyTime_t")
    RefuseValue(exact >= 0.0, "sleep length must be non-negative")
    # Never too short.
    exact *= 1e9
    nanoseconds = int(exact)
    if nanoseconds < exact:
        nanoseconds += 1
    end = monotonic_ns() + nanoseconds
    _wake()
    while TimeSleep(nanoseconds):
        _wake()
        nanoseconds = max(end - monotonic_ns(), 0)

_IS_WINDOWS = sys.platform == "win32"

CLOCK_REALTIME = 0
CLOCK_MONOTONIC = 6 if sys.platform == "darwin" else 1
CLOCK_MONOTONIC_RAW = 4
CLOCK_PROCESS_CPUTIME_ID = 12 if sys.platform == "darwin" else 2
CLOCK_THREAD_CPUTIME_ID = 16 if sys.platform == "darwin" else 3
CLOCK_MONOTONIC_RAW_APPROX = 5
CLOCK_UPTIME_RAW = 8
CLOCK_UPTIME_RAW_APPROX = 9
CLOCK_BOOTTIME = 7
CLOCK_TAI = 11

def clock_gettime(clk_id: int, /) -> float:
    return clock_gettime_ns(clk_id) / 1e9

def clock_gettime_ns(clk_id: int, /) -> int:
    return _call(25, clk_id)

def clock_getres(clk_id: int, /) -> float:
    return _call(25, clk_id, 1) * 1e-9

def clock_settime(clk_id: int, time: int | float, /) -> None:
    clock_settime_ns(clk_id, floor(time * 1e9))

def clock_settime_ns(clk_id: int, time: int, /) -> None:
    _call(38, clk_id, time)

class _ClockInfo:
    def __init__(self, implementation: str, monotonic: bool, adjustable: bool, resolution: float) -> None:
        self.implementation = implementation
        self.monotonic = monotonic
        self.adjustable = adjustable
        self.resolution = resolution

    def __repr__(self) -> str:
        first = f"namespace(implementation={self.implementation!r}, monotonic={self.monotonic}"
        return f"{first}, adjustable={self.adjustable}, resolution={self.resolution})"

# How exact the clocks of Windows are.
_TICK = 1e-07

def get_clock_info(name: str, /) -> _ClockInfo:
    if _IS_WINDOWS and name == "time":
        return _ClockInfo("GetSystemTimePreciseAsFileTime()", False, True, _TICK)
    if _IS_WINDOWS and name in ("process_time", "thread_time"):
        return _ClockInfo("GetProcessTimes()" if name == "process_time" else "GetThreadTimes()", True, False, _TICK)
    if name == "time":
        return _clock_info("CLOCK_REALTIME", CLOCK_REALTIME, False)
    if name == "process_time":
        return _clock_info("CLOCK_PROCESS_CPUTIME_ID", CLOCK_PROCESS_CPUTIME_ID, True)
    if name == "thread_time":
        return _clock_info("CLOCK_THREAD_CPUTIME_ID", CLOCK_THREAD_CPUTIME_ID, True)
    if name != "monotonic" and name != "perf_counter":
        raise ValueError("unknown clock")
    if _IS_WINDOWS:
        return _ClockInfo("QueryPerformanceCounter()", True, False, _TICK)
    if sys.platform != "darwin":
        return _clock_info("CLOCK_MONOTONIC", CLOCK_MONOTONIC, True)
    exactness = _call(25, CLOCK_UPTIME_RAW, 1)
    # The system rounds the 125 / 3 nanoseconds of an ARM processor.
    return _ClockInfo("mach_absolute_time()", True, False, (125 / 3 if exactness == 42 else exactness) / 1e9)

def _clock_info(clock: str, number: int, only_forward: bool) -> _ClockInfo:
    return _ClockInfo(f"clock_gettime({clock})", only_forward, not only_forward, _call(25, number, 1) * 1e-9)

_WRONG_TUPLE = "illegal time tuple argument"

# A moment as whole seconds.
def _seconds(moment: float | None, is_local: bool) -> int:
    if moment is None:
        return TimeOf(0) // 1_000_000_000
    RefuseValue(moment == moment, "Invalid value NaN (not a number)")
    RefuseLarge(abs(moment) < 9223372036854775808.0, "timestamp out of range for platform time_t")
    seconds = int(moment // 1)
    _check_moment(seconds, is_local)
    RefuseLater(-62135596800 <= seconds < 253402300800, "a timestamp outside of the years 1 to 9999 is not supported yet")
    return seconds

def _date_of(seconds: int, is_summer: int, zone: str, offset: int) -> struct_time:
    days, rest = divmod(seconds + offset, 86400)
    year, month, day = _day_with(days + 719163)
    of_year = days + 719164 - _number_of(year, 1, 1)
    hour, minute = rest // 3600, rest // 60 % 60
    found = struct_time(year, month, day, hour, minute, rest % 60, (days + 3) % 7, of_year, is_summer)
    found.tm_zone = zone
    found.tm_gmtoff = offset
    return found

def gmtime(seconds: float | None = None, /) -> struct_time:
    return _date_of(_seconds(seconds, False), 0, "GMT" if sys.platform == "linux" else "UTC", 0)

def localtime(seconds: float | None = None, /) -> struct_time:
    whole = _seconds(seconds, True)
    # Nobody knows whether it was summer before 1970.
    is_summer = -1 if _IS_WINDOWS and whole < 0 else TimeIsSummer(whole)
    return _date_of(whole, is_summer, TimeText("%Z", whole, 1), TimeOffset(whole))

def mktime(time_tuple: struct_time, /) -> float:
    return mktime(tuple(time_tuple))

def mktime(time_tuple: tuple[int, ...], /) -> float:
    if len(time_tuple) != 9:
        raise TypeError(f"mktime(): {_WRONG_TUPLE}")
    year, month, day, hour, minute, second, _, _, is_summer = time_tuple
    years, months = divmod(month - 1, 12)
    year += years
    RefuseLater(0 < year < 10000, "a year outside of 1 to 9999 is not supported yet")
    days = _number_of(year, months + 1, 1) - 719163 + day - 1
    found = TimeBack(((days * 24 + hour) * 60 + minute) * 60 + second, is_summer)
    if _IS_WINDOWS and found < 0:
        raise OverflowError("mktime argument out of range")
    return float(found)

tzname: tuple[str, str] = _zones()[:2]
timezone: int = _zones()[2]
altzone: int = _zones()[3]
daylight: int = _zones()[4]

def tzset() -> None:
    global tzname, timezone, altzone, daylight
    TimeZone("=" + _environ["TZ"] if "TZ" in _environ else "")
    winter, summer, timezone, altzone, daylight = _zones()
    tzname = (winter, summer)

# What stands for several others.
_LONGER = {"D": "%m/%d/%y", "F": "%Y-%m-%d", "h": "%b", "R": "%H:%M", "T": "%H:%M:%S"}

def _check(date: tuple[int, ...], function: str) -> tuple[int, ...]:
    if len(date) != 9:
        raise TypeError(f"{function}(): {_WRONG_TUPLE}")
    year, month, day, hour, minute, second, weekday, of_year, is_summer = date
    for number, low, high, what in (
        (month, 0, 12, "month"), (day, 0, 31, "day of month"), (hour, 0, 23, "hour"), (minute, 0, 59, "minute"),
        (second, 0, 61, "seconds"), (weekday, -1, 1 << 30, "day of week"), (of_year, 0, 366, "day of year"),
    ):
        if not low <= number <= high:
            raise ValueError(f"{what} out of range")
    RefuseLarge(abs(year) < 1 << 31, "signed integer is greater than maximum")
    return year, month or 1, day or 1, hour, minute, second, weekday % 7, of_year or 1, is_summer

def asctime() -> str:
    return asctime(tuple(localtime()))

def asctime(time_tuple: struct_time, /) -> str:
    return asctime(tuple(time_tuple))

def asctime(time_tuple: tuple[int, ...], /) -> str:
    year, month, day, hour, minute, second, weekday, _, _ = _check(time_tuple, "asctime")
    names = "MonTueWedThuFriSatSun"[3 * weekday:][:3], "JanFebMarAprMayJunJulAugSepOctNovDec"[3 * month - 3:][:3]
    return f"{names[0]} {names[1]} {day:2d} {hour:02d}:{minute:02d}:{second:02d} {year}"

def ctime(seconds: float | None = None, /) -> str:
    return asctime(localtime(seconds))

# The year and the number of a week from Monday to Sunday that has most of its days in this year.
def _iso_week(year: int, weekday: int, of_year: int) -> tuple[int, int]:
    week = (of_year - weekday + 9) // 7
    if week < 1:
        year -= 1
        week = (of_year + (366 if _is_longer(year) else 365) - weekday + 9) // 7
    elif week == 53 and of_year - weekday + 2 >= (366 if _is_longer(year) else 365):
        return year + 1, 1
    return year, week

def _shown_offset(offset: int) -> str:
    minutes = abs(offset) // 60
    return f"{'-' if offset < 0 else '+'}{minutes // 60:02d}{minutes % 60:02d}"

# What can stand between a `%` and its letter.
_FILLS = ("#",) if _IS_WINDOWS else ("-", "_", "0")

def _shown(format: str, date: tuple[int, ...], zone: str, offset: str) -> str:
    year, month, day, hour, minute, second, weekday, of_year, _ = date
    if _IS_WINDOWS:
        if not 1 <= year <= 9999:
            raise ValueError("strftime() requires year in [1; 9999]")
        _check_format(format)
    RefuseLater(year >= 0, "a year before 0 is not supported yet")
    out: list[str] = []
    at = 0
    while (start := format.find("%", at)) >= 0:
        out.append(format[at:start])
        fill = format[start + 1:start + 2]
        if fill not in _FILLS or len(format) < start + 3:
            fill = ""
        letter = format[start + 1 + len(fill):start + 2 + len(fill)]
        at = start + 2 + len(fill)
        if fill == "#":
            RefuseLater(letter not in "cCDeFgGrRTuVx", "this format of a time is not supported yet")
            fill = "#" if letter in "dHIjmMSUwWyY" else ""
        number, size, usual = -1, 2, "0"
        match letter:
            case "a":
                out.append(_SHORT_DAYS[weekday])
            case "A":
                out.append(_DAYS[weekday])
            case "b":
                out.append(_SHORT_MONTHS[month - 1])
            case "B":
                out.append(_MONTHS[month - 1])
            case "C":
                number = year // 100
            case "d":
                number = day
            case "e":
                number, usual = day, " "
            case "g":
                number = _iso_week(year, weekday, of_year)[0] % 100
            case "G":
                number, size = _iso_week(year, weekday, of_year)[0], 4
            case "H":
                number = hour
            case "I":
                number = (hour + 11) % 12 + 1
            case "j":
                number, size = of_year, 3
            case "k":
                number, usual = hour, " "
            case "l":
                number, usual = (hour + 11) % 12 + 1, " "
            case "m":
                number = month
            case "M":
                number = minute
            case "n":
                out.append("\n")
            case "p":
                out.append(_HALVES[hour >= 12])
            case "S":
                number = second
            case "t":
                out.append("\t")
            case "u":
                number, size = weekday + 1, 1
            case "U":
                number = (of_year + 6 - (weekday + 1) % 7) // 7
            case "V":
                number = _iso_week(year, weekday, of_year)[1]
            case "w":
                number, size = (weekday + 1) % 7, 1
            case "W":
                number = (of_year + 6 - weekday) // 7
            case "y":
                number = year % 100
            case "Y":
                number, size = year, 4
            case "z":
                out.append(offset)
            case "Z":
                out.append(zone)
            case "%":
                out.append("%")
            case "c" | "x" | "X" | "r" if not fill:
                out.append(_shown(_FORMATS[letter], date, zone, offset))
            case _ if letter in _LONGER and not fill:
                out.append(_shown(_LONGER[letter], date, zone, offset))
            case _:
                RefuseLater(False, "this format of a time is not supported yet")
        if number >= 0:
            RefuseLater(fill in ("", "#") or letter not in "CgGuwyY", "this format of a time is not supported yet")
            shown = str(number)
            out.append(shown if fill in ("-", "#") else shown.rjust(size, " " if (fill or usual) in " _" else "0"))
    return "".join(out) + format[at:]

def strftime(format: str, /) -> str:
    return strftime(format, localtime())

def strftime(format: str, time_tuple: struct_time, /) -> str:
    return _shown_in(format, _check(tuple(time_tuple), "strftime"), time_tuple.tm_zone, time_tuple.tm_gmtoff)

def strftime(format: str, time_tuple: tuple[int, ...], /) -> str:
    return _shown_in(format, _check(time_tuple, "strftime"), None, None)

def _shown_in(format: str, date: tuple[int, ...], zone: str | None, offset: int | None) -> str:
    if "%Z" not in format and "%z" not in format and ("%c" not in format or "%Z" not in _FORMATS["c"]):
        return _shown(format, date, "", "")
    is_summer = date[8]
    # Only some systems look at the offset itself, and Windows doesn't look at the zone either.
    if offset is None or sys.platform != "linux":
        RefuseLater(is_summer >= 0 or sys.platform == "darwin", "the zone of a time without one is not supported yet")
        offset = -(altzone if is_summer > 0 else timezone)
    if zone is None or _IS_WINDOWS:
        zone = tzname[int(is_summer > 0)] if is_summer >= 0 else ""
    return _shown(format, date, zone, _shown_offset(offset) if is_summer >= 0 else "")

def strptime(data_string: str, format: str = "%a %b %d %H:%M:%S %Y", /) -> struct_time:
    found = _found_in(data_string, format)
    _check_day(found.year, found.month, found.day)
    number = _number_of(found.year, found.month, found.day)
    weekday = found.weekday if found.weekday >= 0 else (number + 6) % 7
    of_year = found.of_year or number - _number_of(found.year, 1, 1) + 1
    is_summer = -1
    if name := found.zone:
        names = [zone.lower() for zone in tzname]
        if name.lower() in ("utc", "gmt"):
            is_summer = 0
        elif names[0] != names[1] or not daylight:
            is_summer = int(name.lower() == names[1] and names[0] != names[1])
    result = struct_time(found.year, found.month, found.day, found.hour, found.minute, found.second, weekday, of_year, is_summer)
    result.tm_zone = found.zone
    if (offset := found.offset) is not None:
        result.tm_gmtoff = offset // 1_000_000
    return result
