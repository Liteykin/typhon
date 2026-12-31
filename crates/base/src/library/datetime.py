# Later: datetime_CAPI date.__init_subclass__ time.__init_subclass__ datetime.__init_subclass__
# Dates and times.
import sys
from math import floor, frexp, modf
from builtins.moments import _FORMATS
from builtins.moments import _ahead_of_utc, _check_day, _check_format, _check_moment, _day_with, _first_monday
from builtins.moments import _found_in, _number_in_week, _number_of, struct_time
from typing import ClassVar, NamedTuple, final
from warnings import _deprecated_here
def RefuseLater(allowed: bool, text: str) -> None: ...
def TimeOf(clock: int) -> int: ...
def TimeText(format: str, seconds: int, is_local: int) -> str: ...

_IS_WINDOWS = sys.platform == "win32"

MINYEAR = 1
MAXYEAR = 9999

@final
class timedelta:
    min: ClassVar[timedelta]
    max: ClassVar[timedelta]
    resolution: ClassVar[timedelta]

    def __init__(self, days: int = 0, seconds: int = 0, microseconds: int = 0) -> None:
        more, microseconds = divmod(microseconds, 1_000_000)
        more, seconds = divmod(seconds + more, 86400)
        days += more
        if abs(days) > 999_999_999:
            if abs(days) >= 1 << 31:
                raise OverflowError("Python int too large to convert to C int")
            raise OverflowError(f"days={days}; must have magnitude <= 999999999")
        self.days = days
        self.seconds = seconds
        self.microseconds = microseconds

    def total_seconds(self) -> float:
        return _micros(self) / 1_000_000

    def __repr__(self) -> str:
        parts = [("days", self.days), ("seconds", self.seconds), ("microseconds", self.microseconds)]
        return f"datetime.timedelta({', '.join([f'{name}={value}' for name, value in parts if value]) or '0'})"

    def __str__(self) -> str:
        days = f"{self.days} day{'' if abs(self.days) == 1 else 's'}, " if self.days else ""
        rest = f".{self.microseconds:06d}" if self.microseconds else ""
        return f"{days}{self.seconds // 3600}:{self.seconds // 60 % 60:02d}:{self.seconds % 60:02d}{rest}"

    def __hash__(self) -> int:
        return hash((self.days, self.seconds, self.microseconds))

    def __bool__(self) -> bool:
        return self.days != 0 or self.seconds != 0 or self.microseconds != 0

    def __eq__(self, other: object) -> bool:
        return isinstance(other, timedelta) and self._key() == other._key()

    def __lt__(self, other: timedelta) -> bool:
        return self._key() < other._key()

    def __le__(self, other: timedelta) -> bool:
        return self._key() <= other._key()

    def __gt__(self, other: timedelta) -> bool:
        return self._key() > other._key()

    def __ge__(self, other: timedelta) -> bool:
        return self._key() >= other._key()

    def _key(self) -> tuple[int, int]:
        return self.days, self.seconds * 1_000_000 + self.microseconds

    def __add__(self, other: timedelta) -> timedelta:
        return timedelta(self.days + other.days, self.seconds + other.seconds, self.microseconds + other.microseconds)

    def __sub__(self, other: timedelta) -> timedelta:
        return timedelta(self.days - other.days, self.seconds - other.seconds, self.microseconds - other.microseconds)

    def __neg__(self) -> timedelta:
        return timedelta(-self.days, -self.seconds, -self.microseconds)

    def __pos__(self) -> timedelta:
        return self

    def __abs__(self) -> timedelta:
        return -self if self.days < 0 else self

    def __mul__(self, other: int) -> timedelta:
        return timedelta(self.days * other, self.seconds * other, self.microseconds * other)

    def __mul__(self, other: float) -> timedelta:
        times, parts = _ratio(other)
        return timedelta(0, 0, _nearest(_micros(self) * times, parts))

    def __rmul__(self, other: int) -> timedelta:
        return self * other

    def __rmul__(self, other: float) -> timedelta:
        return self * other

    def __truediv__(self, other: timedelta) -> float:
        return _micros(self) / _micros(other)

    def __truediv__(self, other: int) -> timedelta:
        return timedelta(0, 0, _nearest(_micros(self), other))

    def __truediv__(self, other: float) -> timedelta:
        times, parts = _ratio(other)
        return timedelta(0, 0, _nearest(_micros(self) * parts, times))

    def __floordiv__(self, other: timedelta) -> int:
        return _micros(self) // _micros(other)

    def __floordiv__(self, other: int) -> timedelta:
        return timedelta(0, 0, _micros(self) // other)

    def __mod__(self, other: timedelta) -> timedelta:
        return timedelta(0, 0, _micros(self) % _micros(other))

    def __divmod__(self, other: timedelta) -> tuple[int, timedelta]:
        return self // other, self % other

def timedelta(days: int = 0, seconds: int = 0, microseconds: int = 0, milliseconds: int = 0, minutes: int = 0,
              hours: int = 0, weeks: int = 0) -> timedelta:
    return timedelta(days + weeks * 7, seconds + minutes * 60 + hours * 3600, microseconds + milliseconds * 1000)

def timedelta(days: float = 0.0, seconds: float = 0.0, microseconds: float = 0.0, milliseconds: float = 0.0,
              minutes: float = 0.0, hours: float = 0.0, weeks: float = 0.0) -> timedelta:
    # Only what is left of the smallest parts gets rounded.
    whole = 0
    rest = 0.0
    for value, size in ((microseconds, 1), (milliseconds, 1000), (seconds, 1_000_000), (minutes, 60_000_000),
                        (hours, 3_600_000_000), (days, 86_400_000_000), (weeks, 604_800_000_000)):
        part, units = modf(value)
        whole += int(units) * size
        part, units = modf(part * size)
        whole += int(units)
        rest += part
    down = floor(rest)
    whole += down
    rest -= down
    return timedelta(0, 0, whole + (rest > 0.5 or rest == 0.5 and whole % 2 == 1))

timedelta.min = timedelta(-999_999_999)
timedelta.max = timedelta(999_999_999, 86399, 999_999)
timedelta.resolution = timedelta(0, 0, 1)

def _micros(span: timedelta) -> int:
    return (span.days * 86400 + span.seconds) * 1_000_000 + span.microseconds

# A number as a fraction.
def _ratio(x: float) -> tuple[int, int]:
    if x != x:
        raise ValueError("cannot convert NaN to integer ratio")
    if x - x != 0.0:
        raise OverflowError("cannot convert Infinity to integer ratio")
    part, power = frexp(x)
    whole = int(part * 9007199254740992.0)
    power -= 53
    while whole % 2 == 0 and power < 0:
        whole //= 2
        power += 1
    return (whole << power, 1) if power >= 0 else (whole, 1 << -power)

def _nearest(number: int, by: int) -> int:
    whole, rest = divmod(number, by)
    twice = 2 * rest
    return whole + ((twice > by if by > 0 else twice < by) or twice == by and whole % 2 == 1)

class tzinfo:
    def utcoffset(self, dt: datetime | None, /) -> timedelta | None:
        raise NotImplementedError("a tzinfo subclass must implement utcoffset()")

    def dst(self, dt: datetime | None, /) -> timedelta | None:
        raise NotImplementedError("a tzinfo subclass must implement dst()")

    def tzname(self, dt: datetime | None, /) -> str | None:
        raise NotImplementedError("a tzinfo subclass must implement tzname()")

    def fromutc(self, dt: datetime, /) -> datetime:
        if dt.tzinfo is not self:
            raise ValueError("fromutc: dt.tzinfo is not self")
        offset = dt.utcoffset()
        if offset is None:
            raise ValueError("fromutc: non-None utcoffset() result required")
        summer = dt.dst()
        if summer is None:
            raise ValueError("fromutc: non-None dst() result required")
        dt += offset - summer
        summer = dt.dst()
        if summer is None:
            raise ValueError("fromutc: tz.dst() gave inconsistent results; cannot convert")
        return dt + summer

# Stands for no name.
_UNNAMED = "\0"

@final
class timezone(tzinfo):
    utc: ClassVar[timezone]
    min: ClassVar[timezone]
    max: ClassVar[timezone]

    def __init__(self, offset: timedelta, name: str = _UNNAMED) -> None:
        if not -86400 < offset.days * 86400 + offset.seconds < 86400 or offset.days == -1 and not offset.seconds + offset.microseconds:
            raise ValueError("offset must be a timedelta strictly between -timedelta(hours=24) and "
                             f"timedelta(hours=24), not {offset!r}")
        self._offset = offset
        self._name = name

    def utcoffset(self, dt: datetime | None, /) -> timedelta | None:
        return self._offset

    def dst(self, dt: datetime | None, /) -> timedelta | None:
        return None

    def tzname(self, dt: datetime | None, /) -> str | None:
        return str(self)

    def fromutc(self, dt: datetime, /) -> datetime:
        if dt.tzinfo is not self:
            raise ValueError("fromutc: dt.tzinfo is not self")
        return dt + self._offset

    def __str__(self) -> str:
        return "UTC" + _shown_offset(self._offset, ":") if self._name == _UNNAMED else self._name

    def __repr__(self) -> str:
        if self is timezone.utc:
            return "datetime.timezone.utc"
        name = "" if self._name == _UNNAMED else f", {self._name!r}"
        return f"datetime.timezone({self._offset!r}{name})"

    def __hash__(self) -> int:
        return hash(self._offset)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, timezone) and self._offset == other._offset

def timezone(offset: timedelta, name: str, *, _is_new: bool) -> timezone:
    return timezone(offset, name)

def timezone(offset: timedelta, name: str = _UNNAMED) -> timezone:
    return timezone(offset, name) if offset or name != _UNNAMED else timezone.utc

timezone.utc = timezone(timedelta(0), "UTC", _is_new=True)
timezone.min = timezone(timedelta(-1, 60))
timezone.max = timezone(timedelta(0, 86340))
UTC = timezone.utc

def _shown_offset(offset: timedelta | None, colon: str) -> str:
    if offset is None:
        return ""
    sign = "-" if offset.days < 0 else "+"
    offset = abs(offset)
    shown = f"{sign}{offset.seconds // 3600:02d}{colon}{offset.seconds // 60 % 60:02d}"
    if offset.seconds % 60 or offset.microseconds:
        shown += f"{colon}{offset.seconds % 60:02d}"
    return shown + f".{offset.microseconds:06d}" if offset.microseconds else shown

def _checked_offset(offset: timedelta | None) -> timedelta | None:
    if offset is not None and abs(_micros(offset)) >= 86_400_000_000:
        raise ValueError("offset must be a timedelta strictly between -timedelta(hours=24) and "
                         f"timedelta(hours=24), not {offset!r}")
    return offset


# Stands for a part that stays as it is.
_SAME = -1 << 40

def _check_time(hour: int, minute: int, second: int, microsecond: int, fold: int) -> None:
    if not 0 <= hour <= 23:
        raise ValueError(f"hour must be in 0..23, not {hour}")
    if not 0 <= minute <= 59:
        raise ValueError(f"minute must be in 0..59, not {minute}")
    if not 0 <= second <= 59:
        raise ValueError(f"second must be in 0..59, not {second}")
    if not 0 <= microsecond <= 999_999:
        raise ValueError(f"microsecond must be in 0..999999, not {microsecond}")
    if fold not in (0, 1):
        raise ValueError(f"fold must be either 0 or 1, not {fold}")

class IsoCalendarDate(NamedTuple):
    year: int
    week: int
    weekday: int

    def __repr__(self) -> str:
        return f"datetime.IsoCalendarDate(year={self.year}, week={self.week}, weekday={self.weekday})"

class date:
    min: ClassVar[date]
    max: ClassVar[date]
    resolution: ClassVar[timedelta]

    def __init__(self, year: int, month: int, day: int) -> None:
        _check_day(year, month, day)
        self.year = year
        self.month = month
        self.day = day

    @staticmethod
    def today() -> date:
        now = TimeOf(0) // 1_000_000_000
        return date.fromordinal((now + _ahead_of_utc(now)) // 86400 + 719163)

    @staticmethod
    def fromtimestamp(timestamp: float) -> date:
        return datetime.fromtimestamp(timestamp).date()

    @staticmethod
    def fromordinal(ordinal: int) -> date:
        if ordinal < 1:
            raise ValueError("ordinal must be >= 1")
        year, month, day = _day_with(ordinal)
        return date(year, month, day)

    @staticmethod
    def fromisocalendar(year: int, week: int, day: int) -> date:
        return date.fromordinal(_number_in_week(year, week, day))

    @staticmethod
    def fromisoformat(date_string: str) -> date:
        found = _iso_day(date_string) if len(date_string) in (7, 8, 10) else None
        if found is None:
            raise ValueError(f"Invalid isoformat string: {date_string!r}")
        return date(found[0], found[1], found[2])

    @staticmethod
    def strptime(date_string: str, format: str) -> date:
        return _parsed(date_string, format).date()

    def toordinal(self) -> int:
        return _number_of(self.year, self.month, self.day)

    def weekday(self) -> int:
        return (self.toordinal() + 6) % 7

    def isoweekday(self) -> int:
        return self.weekday() + 1

    def isocalendar(self) -> IsoCalendarDate:
        year = self.year
        number = self.toordinal()
        if number < _first_monday(year):
            year -= 1
        elif self.month == 12 and number >= _first_monday(year + 1):
            year += 1
        week, day = divmod(number - _first_monday(year), 7)
        return IsoCalendarDate(year, week + 1, day + 1)

    def isoformat(self) -> str:
        return f"{self.year:04d}-{self.month:02d}-{self.day:02d}"

    def __str__(self) -> str:
        return self.isoformat()

    def __repr__(self) -> str:
        return f"datetime.date({self.year}, {self.month}, {self.day})"

    def __format__(self, format: str) -> str:
        return self.strftime(format) if format else str(self)

    def ctime(self) -> str:
        return _shown_plainly(self.year, self.month, self.day, 0, 0, 0)

    def strftime(self, format: str) -> str:
        return _shown(format, self.year, (self.toordinal() - 719163) * 86400, 0, None, "")

    def timetuple(self) -> struct_time:
        return _tuple_of(self, 0, -1)

    def replace(self, year: int = _SAME, month: int = _SAME, day: int = _SAME) -> date:
        return date(self.year if year == _SAME else year, self.month if month == _SAME else month,
                    self.day if day == _SAME else day)

    __replace__ = replace

    def _order(self) -> int:
        return (self.year * 16 + self.month) * 32 + self.day

    def __hash__(self) -> int:
        return hash(self._order())

    def __eq__(self, other: object) -> bool:
        return isinstance(other, date) and not isinstance(other, datetime) and self._order() == other._order()

    def __lt__(self, other: date) -> bool:
        return self._order() < _order_of(other, "<")

    def __le__(self, other: date) -> bool:
        return self._order() <= _order_of(other, "<=")

    def __gt__(self, other: date) -> bool:
        return self._order() > _order_of(other, ">")

    def __ge__(self, other: date) -> bool:
        return self._order() >= _order_of(other, ">=")

    def __add__(self, other: timedelta) -> date:
        number = self.toordinal() + other.days
        if not 1 <= number <= 3652059:
            raise OverflowError("date value out of range")
        return date.fromordinal(number)

    def __radd__(self, other: timedelta) -> date:
        return self + other

    def __sub__(self, other: date) -> timedelta:
        if isinstance(other, datetime):
            raise TypeError("unsupported operand type(s) for -: 'datetime.date' and 'datetime.datetime'")
        return timedelta(self.toordinal() - other.toordinal())

    def __sub__(self, other: timedelta) -> date:
        return self + timedelta(-other.days)


def _order_of(other: date, sign: str) -> int:
    if isinstance(other, datetime):
        raise TypeError(f"'{sign}' not supported between instances of 'datetime.date' and 'datetime.datetime'")
    return other._order()


@final
class time:
    min: ClassVar[time]
    max: ClassVar[time]
    resolution: ClassVar[timedelta]

    def __init__(self, hour: int = 0, minute: int = 0, second: int = 0, microsecond: int = 0,
                 tzinfo: tzinfo | None = None, *, fold: int = 0) -> None:
        _check_time(hour, minute, second, microsecond, fold)
        self.hour = hour
        self.minute = minute
        self.second = second
        self.microsecond = microsecond
        self.tzinfo = tzinfo
        self.fold = fold

    @staticmethod
    def fromisoformat(time_string: str) -> time:
        found = _iso_time(time_string.removeprefix("T"))
        if found is None:
            raise ValueError(f"Invalid isoformat string: {time_string!r}")
        hour, minute, second, microsecond, zone = found
        return time(0 if hour == 24 else hour, minute, second, microsecond, zone)

    @staticmethod
    def strptime(date_string: str, format: str) -> time:
        return _parsed(date_string, format).timetz()

    def utcoffset(self) -> timedelta | None:
        return None if self.tzinfo is None else _checked_offset(self.tzinfo.utcoffset(None))

    def dst(self) -> timedelta | None:
        return None if self.tzinfo is None else _checked_offset(self.tzinfo.dst(None))

    def tzname(self) -> str | None:
        return None if self.tzinfo is None else self.tzinfo.tzname(None)

    def isoformat(self, timespec: str = "auto") -> str:
        return (_shown_time(self.hour, self.minute, self.second, self.microsecond, timespec)
                + _shown_offset(self.utcoffset(), ":"))

    def __str__(self) -> str:
        return self.isoformat()

    def __repr__(self) -> str:
        return f"datetime.time({self.hour}, {self.minute}{_shown_rest(self.second, self.microsecond, self.tzinfo, self.fold)})"

    def __format__(self, format: str) -> str:
        return self.strftime(format) if format else str(self)

    def strftime(self, format: str) -> str:
        # The first day of 1900.
        return _shown(format, 1900, -2208988800 + self._seconds(), self.microsecond, self.utcoffset(), self.tzname())

    def replace(self, hour: int = _SAME, minute: int = _SAME, second: int = _SAME, microsecond: int = _SAME, *,
                fold: int = _SAME) -> time:
        return self.replace(hour, minute, second, microsecond, tzinfo=self.tzinfo, fold=fold)

    def replace(self, hour: int = _SAME, minute: int = _SAME, second: int = _SAME, microsecond: int = _SAME, *,
                tzinfo: tzinfo | None, fold: int = _SAME) -> time:
        return time(self.hour if hour == _SAME else hour, self.minute if minute == _SAME else minute,
                    self.second if second == _SAME else second,
                    self.microsecond if microsecond == _SAME else microsecond, tzinfo,
                    fold=self.fold if fold == _SAME else fold)

    __replace__ = replace

    def _seconds(self) -> int:
        return self.hour * 3600 + self.minute * 60 + self.second

    # Microseconds since the day started, by the clock of UTC if there is a zone.
    def _order(self) -> int:
        offset = self.utcoffset()
        return self._seconds() * 1_000_000 + self.microsecond - (0 if offset is None else _micros(offset))

    def _order_with(self, other: time) -> int:
        if (self.utcoffset() is None) != (other.utcoffset() is None):
            raise TypeError("can't compare offset-naive and offset-aware times")
        return self._order()

    def __hash__(self) -> int:
        return hash(self._order())

    def __eq__(self, other: object) -> bool:
        return (isinstance(other, time) and (self.utcoffset() is None) == (other.utcoffset() is None)
                and self._order() == other._order())

    def __lt__(self, other: time) -> bool:
        return self._order_with(other) < other._order()

    def __le__(self, other: time) -> bool:
        return self._order_with(other) <= other._order()

    def __gt__(self, other: time) -> bool:
        return self._order_with(other) > other._order()

    def __ge__(self, other: time) -> bool:
        return self._order_with(other) >= other._order()


def _shown_time(hour: int, minute: int, second: int, microsecond: int, timespec: str) -> str:
    match timespec:
        case "auto":
            shown = f"{hour:02d}:{minute:02d}:{second:02d}"
            return f"{shown}.{microsecond:06d}" if microsecond else shown
        case "hours":
            return f"{hour:02d}"
        case "minutes":
            return f"{hour:02d}:{minute:02d}"
        case "seconds":
            return f"{hour:02d}:{minute:02d}:{second:02d}"
        case "milliseconds":
            return f"{hour:02d}:{minute:02d}:{second:02d}.{microsecond // 1000:03d}"
        case "microseconds":
            return f"{hour:02d}:{minute:02d}:{second:02d}.{microsecond:06d}"
        case _:
            raise ValueError("Unknown timespec value")

# The end of the `repr` of a time, where zeros say nothing.
def _shown_rest(second: int, microsecond: int, zone: tzinfo | None, fold: int) -> str:
    shown = f", {second}, {microsecond}" if microsecond else f", {second}" if second else ""
    if zone is not None:
        shown += f", tzinfo={zone!r}"
    return shown + ", fold=1" if fold else shown

@final
class datetime(date):
    min: ClassVar[datetime]
    max: ClassVar[datetime]
    resolution: ClassVar[timedelta]

    def __init__(self, year: int, month: int, day: int, hour: int = 0, minute: int = 0, second: int = 0,
                 microsecond: int = 0, tzinfo: tzinfo | None = None, *, fold: int = 0) -> None:
        super().__init__(year, month, day)
        _check_time(hour, minute, second, microsecond, fold)
        self.hour = hour
        self.minute = minute
        self.second = second
        self.microsecond = microsecond
        self.tzinfo = tzinfo
        self.fold = fold

    @staticmethod
    def today() -> datetime:
        return datetime.now()

    @staticmethod
    def now(tz: tzinfo | None = None) -> datetime:
        now = TimeOf(0) // 1000
        return _at(now // 1_000_000, now % 1_000_000, tz)

    @staticmethod
    def utcnow(_place: str = __place__) -> datetime:
        _deprecated_here(
            "datetime.datetime.utcnow() is deprecated and scheduled for removal in a future version. "
            "Use timezone-aware objects to represent datetimes in UTC: datetime.datetime.now(datetime.UTC).",
            _place,
        )
        return datetime.now(timezone.utc).replace(tzinfo=None)

    @staticmethod
    def utcfromtimestamp(timestamp: float, _place: str = __place__) -> datetime:
        _deprecated_here(
            "datetime.datetime.utcfromtimestamp() is deprecated and scheduled for removal in a future version. "
            "Use timezone-aware objects to represent datetimes in UTC: datetime.datetime.fromtimestamp(timestamp, datetime.UTC).",
            _place,
        )
        return datetime.fromtimestamp(timestamp, timezone.utc).replace(tzinfo=None)

    @staticmethod
    def fromtimestamp(timestamp: float, tz: tzinfo | None = None) -> datetime:
        if timestamp != timestamp:
            raise ValueError("Invalid value NaN (not a number)")
        if abs(timestamp) >= 9223372036854775808.0:
            raise OverflowError("timestamp out of range for platform time_t")
        part, whole = modf(timestamp)
        return _at(int(whole), round(part * 1e6), tz)

    @staticmethod
    def fromordinal(ordinal: int) -> datetime:
        return datetime.combine(date.fromordinal(ordinal), time())

    @staticmethod
    def fromisocalendar(year: int, week: int, day: int) -> datetime:
        return datetime.fromordinal(_number_in_week(year, week, day))

    @staticmethod
    def fromisoformat(date_string: str) -> datetime:
        if len(date_string) >= 7:
            end = _iso_end(date_string)
            day = _iso_day(date_string[:end])
            found = (0, 0, 0, 0, None) if end == len(date_string) else _iso_time(date_string[end + 1:])
            if day is not None and found is not None:
                hour, minute, second, microsecond, zone = found
                if hour != 24:
                    return datetime(day[0], day[1], day[2], hour, minute, second, microsecond, zone)
                year, month, last = _day_with(date(day[0], day[1], day[2]).toordinal() + 1)
                return datetime(year, month, last, 0, 0, 0, 0, zone)
        raise ValueError(f"Invalid isoformat string: {date_string!r}")

    @staticmethod
    def strptime(date_string: str, format: str) -> datetime:
        return _parsed(date_string, format)

    @staticmethod
    def combine(date: date, time: time) -> datetime:
        return datetime.combine(date, time, time.tzinfo)

    @staticmethod
    def combine(date: date, time: time, tzinfo: tzinfo | None) -> datetime:
        return datetime(date.year, date.month, date.day, time.hour, time.minute, time.second, time.microsecond,
                        tzinfo, fold=time.fold)

    def date(self) -> date:
        return date(self.year, self.month, self.day)

    def time(self) -> time:
        return time(self.hour, self.minute, self.second, self.microsecond, fold=self.fold)

    def timetz(self) -> time:
        return time(self.hour, self.minute, self.second, self.microsecond, self.tzinfo, fold=self.fold)

    def utcoffset(self) -> timedelta | None:
        return None if self.tzinfo is None else _checked_offset(self.tzinfo.utcoffset(self))

    def dst(self) -> timedelta | None:
        return None if self.tzinfo is None else _checked_offset(self.tzinfo.dst(self))

    def tzname(self) -> str | None:
        return None if self.tzinfo is None else self.tzinfo.tzname(self)

    # Seconds since 1970 by the clock of its own zone.
    def _seconds(self) -> int:
        return (self.toordinal() - 719163) * 86400 + self.hour * 3600 + self.minute * 60 + self.second

    def timestamp(self) -> float:
        offset = self.utcoffset()
        if offset is None:
            return _local_seconds(self._seconds(), self.fold) + self.microsecond / 1e6
        return ((self._seconds() * 1_000_000 + self.microsecond) - _micros(offset)) / 1_000_000

    def timetuple(self) -> struct_time:
        summer = self.dst()
        return _tuple_of(self, self._seconds() % 86400, -1 if summer is None else int(bool(summer)))

    def utctimetuple(self) -> struct_time:
        utc = self - (self.utcoffset() or timedelta(0))
        return _tuple_of(utc, utc._seconds() % 86400, 0)

    def astimezone(self, tz: tzinfo | None = None) -> datetime:
        if tz is not None and tz is self.tzinfo:
            return self
        offset = self.utcoffset()
        if offset is None:
            seconds = self._seconds()
            offset = timedelta(0, seconds - _local_seconds(seconds, self.fold))
        utc = self.replace(tzinfo=None) - offset
        if tz is None:
            seconds = utc._seconds()
            tz = timezone(timedelta(0, _ahead_of_utc(seconds)), TimeText("%Z", seconds, 1))
        return tz.fromutc(utc.replace(tzinfo=tz))

    def isoformat(self, sep: str = "T", timespec: str = "auto") -> str:
        if len(sep) != 1:
            raise TypeError("isoformat(): argument 'sep' must be a unicode character, "
                            f"not a string of length {len(sep)}")
        return (f"{self.year:04d}-{self.month:02d}-{self.day:02d}{sep}"
                + _shown_time(self.hour, self.minute, self.second, self.microsecond, timespec)
                + _shown_offset(self.utcoffset(), ":"))

    def __str__(self) -> str:
        return self.isoformat(" ")

    def __repr__(self) -> str:
        rest = _shown_rest(self.second, self.microsecond, self.tzinfo, self.fold)
        return f"datetime.datetime({self.year}, {self.month}, {self.day}, {self.hour}, {self.minute}{rest})"

    def ctime(self) -> str:
        return _shown_plainly(self.year, self.month, self.day, self.hour, self.minute, self.second)

    def strftime(self, format: str) -> str:
        return _shown(format, self.year, self._seconds(), self.microsecond, self.utcoffset(), self.tzname())

    def replace(self, year: int = _SAME, month: int = _SAME, day: int = _SAME, hour: int = _SAME, minute: int = _SAME,
                second: int = _SAME, microsecond: int = _SAME, *, fold: int = _SAME) -> datetime:
        return self.replace(year, month, day, hour, minute, second, microsecond, tzinfo=self.tzinfo, fold=fold)

    def replace(self, year: int = _SAME, month: int = _SAME, day: int = _SAME, hour: int = _SAME, minute: int = _SAME,
                second: int = _SAME, microsecond: int = _SAME, *, tzinfo: tzinfo | None, fold: int = _SAME) -> datetime:
        return datetime(self.year if year == _SAME else year, self.month if month == _SAME else month,
                        self.day if day == _SAME else day, self.hour if hour == _SAME else hour,
                        self.minute if minute == _SAME else minute, self.second if second == _SAME else second,
                        self.microsecond if microsecond == _SAME else microsecond, tzinfo,
                        fold=self.fold if fold == _SAME else fold)

    __replace__ = replace

    # Microseconds since 1970, by the clock of UTC if the offset from there is known.
    def _micros_at(self, offset: timedelta | None) -> int:
        return self._seconds() * 1_000_000 + self.microsecond - (0 if offset is None else _micros(offset))

    # The microseconds from another one to this one. In the same zone, only the clock there counts.
    def _since(self, other: date, sign: str) -> int:
        if not isinstance(other, datetime):
            raise TypeError(f"'{sign}' not supported between instances of 'datetime.datetime' and 'datetime.date'")
        if self.tzinfo is other.tzinfo:
            return self._micros_at(None) - other._micros_at(None)
        offset = self.utcoffset()
        others = other.utcoffset()
        if (offset is None) != (others is None):
            raise TypeError("can't compare offset-naive and offset-aware datetimes")
        return self._micros_at(offset) - other._micros_at(others)

    # Whether the clock shows this time twice or never, which makes it equal to none of another zone.
    def _is_unclear(self, offset: timedelta | None) -> bool:
        return self.replace(fold=1 - self.fold).utcoffset() != offset

    def __hash__(self) -> int:
        first = self.replace(fold=0) if self.fold else self
        return hash(self._micros_at(first.utcoffset()))

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, datetime):
            return False
        if self.tzinfo is other.tzinfo:
            return self._micros_at(None) == other._micros_at(None)
        offset = self.utcoffset()
        others = other.utcoffset()
        return ((offset is None) == (others is None) and self._micros_at(offset) == other._micros_at(others)
                and not self._is_unclear(offset) and not other._is_unclear(others))

    def __lt__(self, other: date) -> bool:
        return self._since(other, "<") < 0

    def __le__(self, other: date) -> bool:
        return self._since(other, "<=") <= 0

    def __gt__(self, other: date) -> bool:
        return self._since(other, ">") > 0

    def __ge__(self, other: date) -> bool:
        return self._since(other, ">=") >= 0

    def __add__(self, other: timedelta) -> datetime:
        more, microsecond = divmod(self.microsecond + other.microseconds, 1_000_000)
        seconds = self.hour * 3600 + self.minute * 60 + self.second + other.seconds + more
        number = self.toordinal() + other.days + seconds // 86400
        if not 1 <= number <= 3652059:
            raise OverflowError("date value out of range")
        year, month, day = _day_with(number)
        return datetime(year, month, day, seconds // 3600 % 24, seconds // 60 % 60, seconds % 60, microsecond, self.tzinfo)

    def __radd__(self, other: timedelta) -> datetime:
        return self + other

    def __sub__(self, other: date) -> timedelta:
        if not isinstance(other, datetime):
            raise TypeError("unsupported operand type(s) for -: 'datetime.datetime' and 'datetime.date'")
        span = timedelta(0, self._seconds() - other._seconds(), self.microsecond - other.microsecond)
        if self.tzinfo is other.tzinfo:
            return span
        offset = self.utcoffset()
        others = other.utcoffset()
        if offset is None and others is None:
            return span
        if offset is None or others is None:
            raise TypeError("can't subtract offset-naive and offset-aware datetimes")
        return span + others - offset

    def __sub__(self, other: timedelta) -> datetime:
        return self + -other

# Making one can fail, and what shows that error can compare all of these classes.
date.min = date(1, 1, 1)
date.max = date(9999, 12, 31)
date.resolution = timedelta(1)
time.min = time(0, 0)
time.max = time(23, 59, 59, 999_999)
time.resolution = timedelta(0, 0, 1)
datetime.min = datetime(1, 1, 1)
datetime.max = datetime(9999, 12, 31, 23, 59, 59, 999_999)
datetime.resolution = timedelta(0, 0, 1)

def _tuple_of(day: date, second: int, summer: int) -> struct_time:
    of_year = day.toordinal() - date(day.year, 1, 1).toordinal() + 1
    hour, minute = second // 3600, second // 60 % 60
    return struct_time(day.year, day.month, day.day, hour, minute, second % 60, day.weekday(), of_year, summer)

# The moment some seconds after 1970 started in UTC, by the clock of a zone or of this place.
def _at(seconds: int, microsecond: int, zone: tzinfo | None) -> datetime:
    seconds += microsecond // 1_000_000
    _check_moment(seconds, zone is None)
    RefuseLater(abs(seconds) < 1 << 55, "a timestamp as large as this is not supported yet")
    offset = 0 if zone is not None else _ahead_of_utc(seconds)
    number, rest = divmod(seconds + offset, 86400)
    year, month, day = _day_with(number + 719163)
    # Whether the clock showed the same less than a day ago.
    fold = 0
    if zone is None:
        turned = _ahead_of_utc(seconds - 86400) - offset
        fold = int(turned > 0 and _ahead_of_utc(seconds - turned) == offset + turned)
    found = datetime(year, month, day, rest // 3600, rest // 60 % 60, rest % 60, microsecond % 1_000_000, zone, fold=fold)
    return found if zone is None else zone.fromutc(found)

# The seconds in UTC when the clock of this place shows these.
def _local_seconds(shown: int, fold: int) -> int:
    first = _ahead_of_utc(shown)
    one = shown - first
    second = _ahead_of_utc(one)
    if second == first:
        # The clock can show the same twice.
        second = _ahead_of_utc(one + (86400 if fold else -86400))
        if second == first:
            return one
    other = shown - second
    if _ahead_of_utc(other) == second:
        return other
    if _ahead_of_utc(one) == first:
        return one
    return min(one, other) if fold else max(one, other)

# A moment as a format says. The system does most of it.
# With English names, whatever the language of the program is.
def _shown_plainly(year: int, month: int, day: int, hour: int, minute: int, second: int) -> str:
    weekday = _number_of(year, month, day) % 7
    names = "SunMonTueWedThuFriSat"[3 * weekday:][:3], "JanFebMarAprMayJunJulAugSepOctNovDec"[3 * month - 3:][:3]
    return f"{names[0]} {names[1]} {day:2d} {hour:02d}:{minute:02d}:{second:02d} {year:04d}"

def _shown(format: str, year: int, seconds: int, microsecond: int, offset: timedelta | None, zone: str | None) -> str:
    out: list[str] = []
    at = 0
    while (start := format.find("%", at)) >= 0:
        out.append(format[at:start])
        letter = format[start + 1:start + 2]
        at = start + 2
        if letter == "f":
            letter = f"{microsecond:06d}"
        elif letter == "z":
            letter = _shown_offset(offset, "")
        elif letter == ":" and format[at:at + 1] == "z":
            letter = _shown_offset(offset, ":")
            at += 1
        elif letter == "Z":
            letter = (zone or "").replace("%", "%%")
        elif letter == "c" and "%Z" in _FORMATS["c"]:
            RefuseLater(offset is None, "`%c` with a zone is not supported yet in this language")
            letter = _FORMATS["c"].replace("%Z", "")
        elif letter in ("Y", "C", "F", "G") and year < 1000:
            day = f"{year:04d}-%m-%d"
            iso = date.fromordinal(seconds // 86400 + 719163).isocalendar().year if letter == "G" else 0
            letter = day if letter == "F" else day[:2] if letter == "C" else f"{iso:04d}" if letter == "G" else day[:4]
        else:
            RefuseLater(letter != "s", "`%s` in `strftime` is not supported yet")
            letter = "%" + letter
        out.append(letter)
    whole = "".join(out) + format[at:]
    if _IS_WINDOWS:
        _check_format(whole)
    return TimeText(whole, seconds, 0)

# Two digits of a text, or -1.
def _two(text: str, at: int) -> int:
    part = text[at:at + 2]
    return int(part) if len(part) == 2 and part.isascii() and part.isdigit() else -1

# Where the day in a text ends.
def _iso_end(text: str) -> int:
    if text[4:5] == "-":
        if text[5:6] != "W":
            return 10
        return 8 if text[8:9] != "-" or len(text) > 10 and "0" <= text[10] <= "9" else 10
    if text[4:5] != "W":
        return 8
    digits = 7
    while digits < len(text) and "0" <= text[digits] <= "9":
        digits += 1
    return digits if digits < 9 else 7 + digits % 2

def _iso_day(text: str) -> tuple[int, int, int] | None:
    dash = "-" if text[4:5] == "-" else ""
    start = 4 + len(dash)
    year = _two(text, 0) * 100 + _two(text, 2)
    if _two(text, 0) < 0 or _two(text, 2) < 0:
        return None
    if text[start:start + 1] == "W":
        week = _two(text, start + 1)
        rest = text[start + 3:]
        day = _two("0" + rest.removeprefix(dash), 0) if rest else 1
        if week < 0 or day < 0 or rest and len(rest) != len(dash) + 1 or not rest.startswith(dash) and rest:
            return None
        try:
            return _day_with(_number_in_week(year, week, day))
        except ValueError:
            return None
    month = _two(text, start)
    day = _two(text, start + 2 + len(dash))
    is_right = month >= 0 and day >= 0 and text[start + 2:start + 2 + len(dash)] == dash
    return (year, month, day) if is_right and len(text) == start + 4 + len(dash) else None

# The hours, minutes, seconds and microseconds in a text.
def _iso_clock(text: str) -> tuple[int, int, int, int] | None:
    parts = [_two(text, 0), 0, 0]
    at = 2
    colon = ":" if text[2:3] == ":" else ""
    for place in (1, 2):
        if at == len(text):
            break
        if text[at:at + len(colon)] != colon:
            return None
        parts[place] = _two(text, at + len(colon))
        at += 2 + len(colon)
    rest = text[at:]
    if rest and (colon or rest[0] in ".,"):
        rest = rest[1:] if rest[0] in ".," else ""
        if not rest:
            return None
    if min(parts) < 0 or rest and not (rest.isascii() and rest.isdigit()):
        return None
    return parts[0], parts[1], parts[2], int((rest + "000000")[:6])

def _iso_time(text: str) -> tuple[int, int, int, int, tzinfo | None] | None:
    signs = [text.find(sign) for sign in "-+Z" if sign in text]
    end = signs[0] if signs else len(text)
    clock = _iso_clock(text[:end])
    if clock is None or not text.isascii():
        return None
    zone: tzinfo | None = None
    if text[end:] == "Z":
        zone = timezone.utc
    elif signs:
        offset = _iso_clock(text[end + 1:])
        if offset is None or text[end] == "Z":
            return None
        _check_time(offset[0], offset[1], offset[2], offset[3], 0)
        span = timedelta(0, offset[0] * 3600 + offset[1] * 60 + offset[2], offset[3])
        zone = timezone(-span if text[end] == "-" else span)
    hour, minute, second, microsecond = clock
    if hour == 24 and (minute or second or microsecond):
        raise ValueError("minute, second, and microsecond must be 0 when hour is 24")
    return hour, minute, second, microsecond, zone


def _parsed(text: str, format: str) -> datetime:
    found = _found_in(text, format)
    zone: tzinfo | None = None
    if found.offset is not None:
        offset = timedelta(0, 0, found.offset)
        zone = timezone(offset, found.zone) if found.zone else timezone(offset)
    return datetime(found.year, found.month, found.day, found.hour, found.minute, found.second, found.microsecond, zone)
