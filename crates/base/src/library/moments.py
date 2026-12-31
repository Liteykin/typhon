# Days of the calendar, and moments inside of texts, for `time` and `datetime`.
import sys
from builtins.system import _failure
from typing import Iterable, NamedTuple

def RefuseLater(allowed: bool, text: str) -> None: ...
def TimeOf(clock: int) -> int: ...
def TimeOffset(seconds: int) -> int: ...
def TimeText(format: str, seconds: int, is_local: int) -> str: ...
def LocaleText(what: int, number: int, name: str) -> str: ...
def SysPlatform() -> str: ...
def SystemText(what: int, number: int) -> str: ...

# The days before a month in a year that isn't longer.
_BEFORE: tuple[int, ...] = (0, 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334)

def _is_longer(year: int) -> bool:
    return year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)

def _days_of(year: int, month: int) -> int:
    return 28 + _is_longer(year) if month == 2 else 30 + (month + month // 8) % 2

# The number of a day, where the first one of year 1 is 1.
def _number_of(year: int, month: int, day: int) -> int:
    before = year - 1
    return (before * 365 + before // 4 - before // 100 + before // 400
            + _BEFORE[month] + (month > 2 and _is_longer(year)) + day)

# The year, month and day with a number. This counts years from March on, so that a longer one
# has its day at the end.
def _day_with(number: int) -> tuple[int, int, int]:
    ages, day = divmod(number + 305, 146097)
    year = (day - day // 1460 + day // 36524 - day // 146096) // 365
    day -= 365 * year + year // 4 - year // 100
    month = (5 * day + 2) // 153
    day -= (153 * month + 2) // 5 - 1
    month += 3 if month < 10 else -9
    return year + ages * 400 + (month <= 2), month, day

# The number of the Monday with which the weeks of a year start.
def _first_monday(year: int) -> int:
    first = _number_of(year, 1, 1)
    weekday = (first + 6) % 7
    return first - weekday + (7 if weekday > 3 else 0)

def _check_day(year: int, month: int, day: int) -> None:
    if not 1 <= year <= 9999:
        raise ValueError(f"year must be in 1..9999, not {year}")
    if not 1 <= month <= 12:
        raise ValueError(f"month must be in 1..12, not {month}")
    if not 1 <= day <= 28 and not 1 <= day <= _days_of(year, month):
        raise ValueError(f"day {day} must be in range 1..{_days_of(year, month)} for month {month} in year {year}")

def _number_in_week(year: int, week: int, day: int) -> int:
    if not 1 <= year <= 9999:
        raise ValueError(f"year must be in 1..9999, not {year}")
    first = _first_monday(year)
    if not 1 <= week <= 52 and (week != 53 or first + 364 == _first_monday(year + 1)):
        raise ValueError(f"Invalid week: {week}")
    if not 1 <= day <= 7:
        raise ValueError(f"Invalid weekday: {day} (range is [1, 7])")
    return first + week * 7 + day - 8

# Windows only knows the dates from 1601 on, and up to a day in 3001. For this place, that day ends earlier.
def _check_moment(seconds: int, is_local: bool) -> None:
    if sys.platform == "win32":
        first = -11644473600
        if seconds < first:
            raise OverflowError("timestamp out of range for Windows FILETIME")
        # In the west, it was still the day before. A day later, the clocks are as far behind.
        if is_local and seconds < first + 86400 and seconds + TimeOffset(seconds + 86400) < first:
            raise _failure(-87)
        if seconds > (32536799999 if is_local else 32536850399):
            raise _failure(22)

# How many seconds the clocks of this place are ahead of UTC at a moment.
def _ahead_of_utc(seconds: int) -> int:
    _check_moment(seconds, True)
    return TimeOffset(seconds)

class _Fields(NamedTuple):
    tm_year: int
    tm_mon: int
    tm_mday: int
    tm_hour: int
    tm_min: int
    tm_sec: int
    tm_wday: int
    tm_yday: int
    tm_isdst: int

class struct_time(_Fields):
    __module__ = "time"

    tm_zone: str | None = None
    tm_gmtoff: int | None = None

    def __repr__(self) -> str:
        return (
            f"time.struct_time(tm_year={self.tm_year}, tm_mon={self.tm_mon}, tm_mday={self.tm_mday}, tm_hour={self.tm_hour}, "
            f"tm_min={self.tm_min}, tm_sec={self.tm_sec}, tm_wday={self.tm_wday}, tm_yday={self.tm_yday}, tm_isdst={self.tm_isdst})"
        )

def struct_time(iterable: Iterable[int], /) -> struct_time:
    items = list(iterable)
    if len(items) < 9:
        raise TypeError(f"time.struct_time() takes an at least 9-sequence ({len(items)}-sequence given)")
    if len(items) > 11:
        raise TypeError(f"time.struct_time() takes an at most 11-sequence ({len(items)}-sequence given)")
    RefuseLater(len(items) == 9, "a `struct_time` with a number as its zone is not supported yet")
    a, b, c, d, e, f, g, h, i = items
    return struct_time(a, b, c, d, e, f, g, h, i)

# The zone of this place in winter and in summer of this year: their names, seconds behind UTC, and
# whether they differ. Windows takes an hour for the difference even if there is none.
def _zones() -> tuple[str, str, int, int, int]:
    if sys.platform == "win32":
        winter, summer, behind, has_summer = SystemText(11, 0).split("\0")
        return winter, summer, int(behind), int(behind) - 3600, int(has_summer)
    half = 15778800
    start = TimeOf(0) // 1_000_000_000 // (2 * half) * (2 * half)
    first, second = -TimeOffset(start), -TimeOffset(start + half)
    names = TimeText("%Z", start, 1), TimeText("%Z", start + half, 1)
    if first >= second:
        return names[0], names[1], first, second, int(first > second)
    return names[1], names[0], second, first, 1

# The names in the language of the program, and the formats that it has for `%c` and the like.
_DAYS = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
_SHORT_DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
_MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October",
           "November", "December"]
_SHORT_MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
_HALVES = ["AM", "PM"]
_FORMATS = {"c": "%a %b %e %H:%M:%S %Y", "x": "%m/%d/%y", "X": "%H:%M:%S", "r": "%I:%M:%S %p"}

# The same in small letters, as `strptime` compares them.
_NAMES = {
    "%A": ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"],
    "%a": ["mon", "tue", "wed", "thu", "fri", "sat", "sun"],
    "%B": ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october",
           "november", "december"],
    "%b": ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"],
    "%p": ["am", "pm"],
}

# Takes all of them from the language that the system has for times now.
def _learn_names() -> None:
    # The numbers of the first items: days, months, and four formats.
    places = (7, 14, 21, 33, 1, 2, 3, 4)
    if SysPlatform() == "linux":
        places = (0x20007, 0x20000, 0x2001A, 0x2000E, 0x20028, 0x20029, 0x2002A, 0x2002B)
    days, short_days, months, short_months, *formats = places
    _DAYS[:] = [LocaleText(2, days + (day + 1) % 7, "") for day in range(7)]
    _SHORT_DAYS[:] = [LocaleText(2, short_days + (day + 1) % 7, "") for day in range(7)]
    _MONTHS[:] = [LocaleText(2, months + month, "") for month in range(12)]
    _SHORT_MONTHS[:] = [LocaleText(2, short_months + month, "") for month in range(12)]
    _HALVES[:] = [TimeText("%p", 43200 * half, 0) for half in range(2)]
    for letter, place in zip("cxXr", formats):
        _FORMATS[letter] = LocaleText(2, place, "")
    if not _FORMATS["r"] or not TimeText("%r", 0, 0):
        _FORMATS["r"] = "%I:%M:%S %p" if SysPlatform() == "linux" else ""
    for step, names in zip(("%A", "%a", "%B", "%b", "%p"), (_DAYS, _SHORT_DAYS, _MONTHS, _SHORT_MONTHS, _HALVES)):
        _NAMES[step] = [name.lower() for name in names]

# Windows refuses any other letter after a `%`, where a `#` can stand in between.
def _check_format(format: str) -> None:
    for part in format.replace("%%", "").split("%")[1:]:
        letter = part.removeprefix("#")[:1]
        RefuseLater(letter not in ("E", "O"), "this format of a time is not supported yet")
        if not letter or letter not in "aAbBcCdDeFgGhHIjmMnprRStTuUVwWxXyYzZ":
            raise ValueError("Invalid format string")

# For each directive the fewest and most digits, and the lowest and highest number.
_NUMBERS = {"%d": (1, 2, 1, 31), "%f": (1, 6, 0, 999_999), "%H": (1, 2, 0, 23), "%I": (1, 2, 1, 12),
            "%G": (4, 4, 0, 9999), "%j": (1, 3, 1, 366), "%m": (1, 2, 1, 12), "%M": (1, 2, 0, 59),
            "%S": (1, 2, 0, 61), "%U": (1, 2, 0, 53), "%W": (1, 2, 0, 53), "%w": (1, 1, 0, 6), "%u": (1, 1, 1, 7),
            "%V": (1, 2, 1, 53), "%y": (2, 2, 0, 99), "%Y": (4, 4, 0, 9999)}

# What stands for several others, or for the same as another one.
_LONGER = {"D": "%m/%d/%y", "F": "%Y-%m-%d", "T": "%H:%M:%S", "R": "%H:%M", "k": "%H", "l": "%I", "e": "%d", "P": "%p",
           "t": "%n"}

# The parts of a format: directives, single letters, and one space for any number of them.
def _steps(format: str) -> list[str]:
    steps: list[str] = []
    at = 0
    while at < len(format):
        letter = format[at]
        at += 1
        if letter.isspace():
            if not steps or steps[-1] != " ":
                steps.append(" ")
        elif letter != "%":
            steps.append(letter)
        else:
            start = at
            while format[at:at + 1] in ("-", "_", "#") or format[at:at + 1].isdigit():
                at += 1
            at += format[at:at + 1] in ("O", "E")
            at += format[at:at + 1] == ":"
            at += 1
            what = format[start:at]
            RefuseLater(not what.startswith("O"), "`%O` in `strptime` is not supported yet")
            if not what.strip():
                raise ValueError(f"stray % in format '{format}'")
            if what in _FORMATS:
                steps += _steps(_FORMATS[what].replace("%_", "%").replace("%-", "%"))
            elif what in _LONGER:
                steps += _steps(_LONGER[what])
            elif "%" + what in _NUMBERS or what in ("a", "A", "b", "B", "p", "z", ":z", "Z", "n", "%"):
                RefuseLater(what == "n" or what == "%" or "%" + what not in steps, "the same directive twice in `strptime` is not supported yet")
                steps.append("%" + what)
            else:
                raise ValueError(f"'{what}' is a bad directive in format '{format}'")
    return steps

# Every place where a step can end in a text, the best one first.
def _ends(step: str, text: str, at: int) -> list[int]:
    if step in _NUMBERS:
        fewest, most, low, high = _NUMBERS[step]
        ends: list[int] = []
        for size in range(most, fewest - 1, -1):
            digits = text[at:at + size]
            # Python takes a week 0 here, which no year has.
            lowest = 0 if step == "%V" and size == 1 else low
            if len(digits) == size and digits.isdecimal() and lowest <= int(digits) <= high:
                ends.append(at + size)
        if step in ("%d", "%H", "%I") and text[at:at + 1] == " " and text[at + 1:at + 2].isdecimal():
            if int(text[at + 1]) >= low:
                ends.append(at + 2)
        return ends
    match step:
        case " " | "%n":
            end = at
            while text[end:end + 1].isspace():
                end += 1
            return list(range(end, at - (step == "%n"), -1))
        case "%z" | "%:z":
            return _ends_of_offset(text, at, step == "%:z")
        case "%A" | "%a" | "%B" | "%b" | "%p":
            names = _NAMES[step]
            ends = [at + len(name) for name in names if name and text[at:at + len(name)].lower() == name]
            return sorted(ends, reverse=True) if any(names) else [at]
        case "%Z":
            names = sorted(["utc", "gmt", *[zone.lower() for zone in _zones()[:2]]], key=len, reverse=True)
        case "'":
            names = ["'", "\u02bc"]
        case _:
            names = [step[-1].lower()]
    return [at + len(name) for name in names if text[at:at + len(name)].lower() == name]

def _ends_of_offset(text: str, at: int, has_colons: bool) -> list[int]:
    ends = [at]
    if text[at:at + 1] == "Z":
        return [at + 1, at]
    if text[at:at + 1] in ("+", "-") and text[at + 1:at + 3].isdecimal() and len(text) > at + 2:
        end = at + 3
        for _ in range(2):
            end += 1 if text[end:end + 1] == ":" else 9 * has_colons
            if len(text) < end + 2 or not text[end:end + 2].isdecimal() or int(text[end]) > 5:
                return ends[::-1]
            end += 2
            ends.append(end)
        if text[end:end + 1] == ".":
            for size in range(1, 7):
                if text[end + 1:end + 1 + size].isdecimal() and len(text) > end + size:
                    ends.append(end + 1 + size)
    return ends[::-1]

def _fits(steps: list[str], text: str, ends: list[int]) -> bool:
    if len(ends) > len(steps):
        return True
    for end in _ends(steps[len(ends) - 1], text, ends[-1]):
        ends.append(end)
        if _fits(steps, text, ends):
            return True
        ends.pop()
    return False

# What a text says about a moment. Without a day or a day of the week, `-1` stands for it.
class _Found:
    def __init__(self, year: int, month: int, day: int, of_year: int) -> None:
        self.year = year
        self.month = month
        self.day = day
        self.of_year = of_year
        self.has_year = True
        self.hour = 0
        self.minute = 0
        self.second = 0
        self.microsecond = 0
        self.weekday = -1
        # In microseconds.
        self.offset: int | None = None
        self.zone: str | None = None

def _found_in(text: str, format: str) -> _Found:
    steps = _steps(format)
    has_year = "%Y" in steps or "%y" in steps or "%G" in steps
    if "%d" in steps and not has_year:
        RefuseLater("%d" in format, "a day without a year in `strptime` is not supported yet")
        raise ValueError("Day of month directive '%d' may not be used without a year directive. Parsing dates involving "
                         "a day of month without a year is ambiguous and fails to parse leap day. Add a year to the "
                         "input and format. See https://github.com/python/cpython/issues/70647.")
    ends = [0]
    if not _fits(steps, text, ends):
        raise ValueError(f"time data {text!r} does not match format {format!r}")
    found = {step: text[ends[at]:ends[at + 1]] for at, step in enumerate(steps) if step[0] == "%" and len(step) > 1}
    if ends[-1] != len(text):
        rest = text[ends[-1]:]
        if found.get("%:z") and rest[0] != ":":
            raise ValueError(f"Missing colon in %:z before '{rest}', got '{text}'")
        raise ValueError(f"unconverted data remains: {rest}")
    number = {step: int(value) for step, value in found.items() if step in _NUMBERS}
    year = 1900
    month = 1
    hour = 0
    weekday = -1
    for step, shown in found.items():
        value = number.get(step, 0)
        match step:
            case "%Y":
                year = value
            case "%y":
                year = value + (2000 if value <= 68 else 1900)
            case "%m":
                month = value
            case "%H":
                hour = value
            case "%I":
                hour = value % 12 + (12 if found.get("%p", "").lower() == (_NAMES["%p"][1] or "pm") else 0)
            case "%B" | "%b":
                month = _NAMES[step].index(shown.lower()) + 1
            case "%A" | "%a":
                weekday = _NAMES[step].index(shown.lower())
            case "%u":
                weekday = value - 1
            case "%w":
                weekday = (value + 6) % 7
    day = number.get("%d", 1)
    of_year = number.get("%j", 0)
    if "%G" in number:
        if of_year:
            raise ValueError("Day of the year directive '%j' is not compatible with ISO year directive '%G'. "
                             "Use '%Y' instead.")
        if "%V" not in number or weekday < 0:
            raise ValueError("ISO year directive '%G' must be used with the ISO week directive '%V' and a weekday "
                             "directive ('%A', '%a', '%w', or '%u').")
        if "%U" not in number and "%W" not in number:
            year, month, day = _day_with(_number_in_week(number["%G"], number["%V"], weekday + 1))
    elif "%V" in number:
        if not has_year or weekday < 0:
            raise ValueError("ISO week directive '%V' must be used with the ISO year directive '%G' and a weekday "
                             "directive ('%A', '%a', '%w', or '%u').")
        raise ValueError("ISO week directive '%V' is incompatible with the year directive '%Y'. Use the ISO year '%G' "
                         "instead.")
    if of_year or weekday >= 0 and ("%U" in number or "%W" in number):
        _check_day(year, 1, 1)
        first = _number_of(year, 1, 1)
        place = of_year
        if not of_year:
            # Weeks start on a Sunday or a Monday, and the days before the first one are in week 0.
            is_sunday = [step for step in number if step in ("%U", "%W")][-1] == "%U"
            week = number["%U" if is_sunday else "%W"]
            before = (first + 6 + is_sunday) % 7 or (7 if week else 0)
            place = week * 7 + (weekday + is_sunday) % 7 + 1 - before
        year, month, day = _day_with(first + place - 1)
        # Python doesn't start again after the last day of a year.
        of_year = max(place, 0)
    result = _Found(year, month, day, of_year)
    result.has_year = has_year
    result.weekday = weekday
    result.hour, result.minute, result.second = hour, number.get("%M", 0), number.get("%S", 0)
    result.microsecond = int((found["%f"] + "00000")[:6]) if "%f" in found else 0
    result.zone = found.get("%Z")
    if offset := found.get("%z") or found.get("%:z"):
        result.offset = _parsed_offset(offset)
    return result

def _parsed_offset(shown: str) -> int:
    offset = 0
    if shown != "Z":
        digits = shown
        if digits[3] == ":":
            digits = digits[:3] + digits[4:]
            if len(digits) > 5:
                if digits[5] != ":":
                    raise ValueError(f"Inconsistent use of : in {shown}")
                digits = digits[:5] + digits[6:]
        seconds = int(digits[1:3]) * 3600 + int(digits[3:5]) * 60 + int(digits[5:7] or 0)
        offset = seconds * 1_000_000 + int((digits[8:] + "000000")[:6])
        if digits[0] == "-":
            offset = -offset
    return offset
