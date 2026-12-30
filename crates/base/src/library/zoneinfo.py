# The time zones of the system, by their names.
import os
from bisect import bisect_right
from datetime import datetime, timedelta, tzinfo
from io import BufferedIOBase, BufferedReader, BytesIO, open
from struct import error as _StructError
from typing import Iterable, Sequence, StrPath
from warnings import _show_from
def RefuseLater(allowed: bool, text: str) -> None: ...

class ZoneInfoNotFoundError(KeyError):
    __module__ = "zoneinfo._common"

class InvalidTZPathWarning(RuntimeWarning):
    __module__ = "zoneinfo._tzpath"

def _relative(paths: list[str]) -> str:
    return "Paths should be absolute but found the following relative paths:\n    " + "\n    ".join(paths)

def _usual_folders() -> tuple[str, ...]:
    if "PYTHONTZPATH" not in os.environ:
        return ("/usr/share/zoneinfo", "/usr/lib/zoneinfo", "/usr/share/lib/zoneinfo", "/etc/zoneinfo")
    paths = [path for path in os.environ["PYTHONTZPATH"].split(":") if path]
    wrong = [path for path in paths if not path.startswith("/")]
    if wrong:
        text = "Invalid paths specified in PYTHONTZPATH environment variable. " + _relative(wrong)
        _show_from(InvalidTZPathWarning(text), "zoneinfo")
    return tuple([path for path in paths if path.startswith("/")])

# The folders with the files of the zones.
TZPATH = _usual_folders()

def reset_tzpath(to: Sequence[StrPath] | None = None) -> None:
    global TZPATH
    if to is None:
        TZPATH = _usual_folders()
        return
    paths = [str(path) for path in to]
    wrong = [path for path in paths if not path.startswith("/")]
    if wrong:
        raise ValueError(_relative(wrong))
    TZPATH = tuple(paths)

def _is_zone(path: str) -> bool:
    try:
        with open(path, "rb") as file:
            return file.read(4) == b"TZif"
    except OSError:
        return False

def available_timezones() -> set[str]:
    found: set[str] = set()
    for folder in TZPATH:
        for place, folders, files in os.walk(folder):
            if place == folder:
                folders[:] = [name for name in folders if name not in ("right", "posix")]
            for name in files:
                path = os.path.join(place, name)
                if _is_zone(path):
                    found.add(os.path.relpath(path, folder))
    found.discard("posixrules")
    return found

# What a clock shows for some time: how far it is from UTC, how much of this is for the summer, and a name.
class _Clock:
    def __init__(self, offset: int, summer: int, name: str) -> None:
        self.offset = offset
        self.span = timedelta(0, offset)
        self.summer = timedelta(0, summer)
        self.name = name
        if not -86400 < offset < 86400:
            raise ValueError("offset must be a timedelta strictly between -timedelta(hours=24) and "
                             f"timedelta(hours=24), not {self.span!r}")

    def _key(self) -> tuple[timedelta, timedelta, str]:
        return self.span, self.summer, self.name

_UTC = _Clock(0, 0, "UTC")

# A day of every year, and a time on it.
class _Turn:
    # The days are the first ones of `month` with this day of the week, or are counted if `month` is 0.
    def __init__(self, month: int, week: int, day: int, has_leap: bool, seconds: int) -> None:
        self._month = month
        self._week = week
        self._day = day
        self._has_leap = has_leap
        self._seconds = seconds

    # Seconds since 1970 on this clock.
    def _moment(self, year: int) -> int:
        start = datetime(year, 1, 1).toordinal() - 719163
        is_leap = year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)
        if self._month == 0:
            days = start + self._day - 1
            if not self._has_leap and is_leap and self._day >= 60:
                days += 1
            return days * 86400 + self._seconds
        first = datetime(year, self._month, 1)
        length = 28 + is_leap if self._month == 2 else 30 + (self._month + self._month // 8) % 2
        day = (self._day - first.isoweekday()) % 7 + 7 * (self._week - 1)
        if day >= length:
            day -= 7
        return (first.toordinal() - 719163 + day) * 86400 + self._seconds

# How a zone goes on after the last change that its file lists.
class _Rest:
    def __init__(self, usual: _Clock, summer: _Clock | None, start: _Turn | None, end: _Turn | None) -> None:
        self._usual = usual
        self._summer = summer
        self._start = start
        self._end = end

    # Which clock shows some seconds. `fold` says which of two moments that look the same.
    def _shown(self, seconds: int, year: int, fold: int) -> _Clock:
        if self._summer is None or self._start is None or self._end is None:
            return self._usual
        start, end = self._start._moment(year), self._end._moment(year)
        more = self._summer.offset - self._usual.offset
        if fold == int(more >= 0):
            end -= more
        else:
            start += more
        return self._summer if _is_between(start, seconds, end) else self._usual

    # The clock at a moment in UTC, and whether it shows this time again.
    def _known(self, seconds: int, year: int) -> tuple[_Clock, bool]:
        if self._summer is None or self._start is None or self._end is None:
            return self._usual, False
        start = self._start._moment(year) - self._usual.offset
        end = self._end._moment(year) - self._summer.offset
        more = self._summer.offset - self._usual.offset
        again = end if more > 0 else start
        clock = self._summer if _is_between(start, seconds, end) else self._usual
        return clock, again <= seconds < again + abs(more)

def _is_between(start: int, place: int, end: int) -> bool:
    return start <= place < end if start < end else not end <= place < start

# Reads what a file says about the time after its last change, as POSIX writes it.
class _Rule:
    def __init__(self, text: bytes) -> None:
        self._whole = text
        self._text = text.decode("latin-1")
        self._at = 0

    def _next(self) -> str:
        return self._text[self._at:self._at + 1]

    def _name(self, kind: str) -> str:
        start = self._at
        if self._next() == "<":
            end = self._text.find(">", start)
            name = self._text[start + 1:max(end, 0)]
            if not name or not name.isascii() or not name.replace("+", "0").replace("-", "0").isalnum():
                raise ValueError(f"Invalid {kind} format in {self._whole!r}")
            self._at = end + 1
            return name
        while self._next().isalpha() and self._next().isascii():
            self._at += 1
        if self._at == start:
            raise ValueError(f"Invalid {kind} format in {self._whole!r}")
        return self._text[start:self._at]

    # The next number with at most some digits, or -1.
    def _number(self, least: int, most: int) -> int:
        start = self._at
        while self._at < start + most and self._next() in "0123456789" and self._next():
            self._at += 1
        return int(self._text[start:self._at]) if self._at >= start + least else -1

    # Hours, and maybe minutes and seconds. Returns `None` if there are none.
    def _time(self, most: int) -> int | None:
        sign = -1 if self._next() == "-" else 1
        if self._next() in ("+", "-"):
            self._at += 1
        hours = self._number(1, 3)
        if not 0 <= hours <= most:
            return None
        seconds = hours * 3600
        for size in (60, 1):
            if self._next() != ":":
                break
            self._at += 1
            part = self._number(2, 2)
            if not 0 <= part < 100:
                return None
            seconds += part * size
        return sign * seconds

    def _turn(self) -> _Turn:
        month, week, has_leap = 0, 0, True
        is_right = self._next() == ","
        self._at += 1
        if self._next() == "M":
            self._at += 1
            month = self._number(1, 2)
            is_right = is_right and 1 <= month <= 12 and self._next() == "."
            self._at += 1
            week = self._number(1, 1)
            is_right = is_right and 1 <= week <= 5 and self._next() == "."
            self._at += 1
            day = self._number(1, 1)
            is_right = is_right and 0 <= day <= 6
        else:
            has_leap = self._next() != "J"
            self._at += 0 if has_leap else 1
            day = self._number(1, 3)
            is_right = is_right and int(not has_leap) <= day <= 365
            day += has_leap
        seconds: int | None = 7200
        if self._next() == "/":
            self._at += 1
            seconds = self._time(167)
        if not is_right or seconds is None:
            raise ValueError(f"Malformed transition rule in TZ string: {self._whole!r}")
        return _Turn(month, week, day, has_leap, seconds)

    def _read(self) -> _Rest:
        name = self._name("STD")
        offset = self._time(24)
        if offset is None:
            raise ValueError(f"Invalid STD offset in {self._whole!r}")
        usual = _Clock(-offset, 0, name)
        if not self._next():
            return _Rest(usual, None, None, None)
        name = self._name("DST")
        other: int | None = offset - 3600
        if self._next() != ",":
            other = self._time(24)
        if other is None:
            raise ValueError(f"Invalid DST offset in {self._whole!r}")
        summer = _Clock(-other, offset - other, name)
        if self._text.count(",", self._at) < 2:
            raise ValueError(f"Missing transition rules in TZ string: {self._whole!r}")
        start, end = self._turn(), self._turn()
        if self._next():
            raise ValueError(f"Extraneous characters at end of TZ string: {self._whole!r}")
        return _Rest(usual, summer, start, end)

def _part(data: bytes, at: int, size: int) -> bytes:
    if at + size > len(data):
        raise _StructError(f"unpack requires a buffer of {size} bytes")
    return data[at:at + size]

def _numbers(data: bytes, size: int) -> list[int]:
    return [int.from_bytes(data[at:at + size], "big", signed=True) for at in range(0, len(data), size)]

class ZoneInfo(tzinfo):
    __module__ = "zoneinfo"

    def __init__(self, _data: bytes, key: str | None, source: str) -> None:
        self._key = key
        self._source = source
        # When something changes, in UTC, and in what a clock shows the first and the second time.
        self._moments: list[int] = []
        self._shown = ([0], [0])
        self._clocks: list[_Clock] = []
        self._rest = _Rest(_UTC, None, None, None)
        self._is_fixed = False
        self._read(_data)

    @staticmethod
    def no_cache(key: str) -> ZoneInfo:
        if key.startswith("/"):
            raise ValueError(f"ZoneInfo keys may not be absolute paths, got: {key}")
        if len(os.path.normpath(key)) != len(key):
            raise ValueError(f"ZoneInfo keys must be normalized relative paths, got: {key}")
        if key in (".", "..") or key.startswith("../"):
            raise ValueError(f"ZoneInfo keys must refer to subdirectories of TZPATH, got: {key}")
        for folder in TZPATH:
            path = os.path.join(folder, key)
            if "\0" not in key and os.path.isfile(path):
                with open(path, "rb") as file:
                    return ZoneInfo(file.read(), key, "")
        raise ZoneInfoNotFoundError(f"No time zone found with key {key}")

    @staticmethod
    def from_file(fobj: BufferedIOBase, /, key: str | None = None) -> ZoneInfo:
        source = f"<_io.BytesIO object at {id(fobj):#x}>"
        if isinstance(fobj, BufferedReader):
            source = repr(fobj)
        elif key is None:
            RefuseLater(isinstance(fobj, BytesIO), "a zone without a key from a file like this one is not supported yet")
        return ZoneInfo(fobj.read(), key, source)

    @staticmethod
    def clear_cache(*, only_keys: Iterable[str] | None = None) -> None:
        if only_keys is None:
            _zones.clear()
        else:
            for key in only_keys:
                _zones.pop(key, None)

    @property
    def key(self) -> str:
        RefuseLater(self._key is not None, "`key` of a zone from a file without one is not supported yet")
        return self._key or ""

    def _read(self, data: bytes) -> None:
        if data[:4] != b"TZif":
            raise ValueError("Invalid TZif file: magic not found")
        version = int(data[4:5]) if data[4:5] != b"\0" else 1
        at, size = 0, 4
        if version > 1:
            # The first half is for programs that only know small numbers.
            head = _numbers(_part(data, 20, 24), 4)
            at = 44 + head[0] + head[1] + head[2] * 8 + head[3] * 5 + head[4] * 6 + head[5]
            size = 8
            if data[at:at + 4] != b"TZif":
                raise ValueError("Invalid TZif file: magic not found")
        head = _numbers(_part(data, at + 20, 24), 4)
        utc, standard, leaps, count, kinds, letters = head
        at += 44
        self._moments = _numbers(_part(data, at, count * size), size)
        at += count * size
        chosen = list(_part(data, at, count))
        at += count
        places = at + 6 * kinds
        names = data[places:places + letters]
        offsets: list[int] = []
        is_summer: list[bool] = []
        titles: list[str] = []
        for start in range(at, places, 6):
            entry = _part(data, start, 6)
            offsets.append(int.from_bytes(entry[:4], "big", signed=True))
            is_summer.append(entry[4] != 0)
            end = names.find(b"\0", entry[5])
            titles.append(names[entry[5]:end].decode())
        for kind in chosen:
            if kind >= kinds:
                raise ValueError(f"Invalid transition index found while reading TZif: {kind}")
        if not kinds:
            raise ValueError("No time zone information found.")
        summers = _summers(chosen, offsets, is_summer)
        clocks = [_Clock(offsets[at], summers[at], titles[at]) for at in range(kinds)]
        first = is_summer.index(False) if False in is_summer else 0
        # The first one is for the time before all changes.
        self._clocks = [clocks[first]] + [clocks[kind] for kind in chosen]
        self._note_shown()
        self._rest = _Rest(self._clocks[-1] if chosen else clocks[-1], None, None, None)
        if version > 1:
            at = places + letters + leaps * (size + 4) + standard + utc
            end = data.find(b"\n", at + 1)
            if data[at:at + 1] != b"\n":
                raise AssertionError(repr(data[at:at + 1]))
            if end < 0:
                raise ValueError("Invalid TZif file: unexpected end of file")
            if end > at + 1:
                self._rest = _Rule(data[at + 1:end])._read()
        after = self._rest
        self._is_fixed = kinds == 1 and after._summer is None and after._usual._key() == clocks[0]._key()

    def _note_shown(self) -> None:
        first: list[int] = []
        second: list[int] = []
        for place, moment in enumerate(self._moments):
            before, after = self._clocks[place].offset, self._clocks[place + 1].offset
            first.append(moment + max(before, after))
            second.append(moment + min(before, after))
        self._shown = (first, second)

    def _clock(self, dt: datetime | None) -> _Clock | None:
        if dt is None:
            return self._rest._usual if self._is_fixed else None
        seconds = dt._seconds()
        moments = self._shown[1] if dt.fold else self._shown[0]
        if not moments or seconds > moments[-1]:
            return self._rest._shown(seconds, dt.year, dt.fold)
        return self._clocks[bisect_right(moments, seconds)]

    def utcoffset(self, dt: datetime | None, /) -> timedelta | None:
        clock = self._clock(dt)
        return None if clock is None else clock.span

    def dst(self, dt: datetime | None, /) -> timedelta | None:
        clock = self._clock(dt)
        return None if clock is None else clock.summer

    def tzname(self, dt: datetime | None, /) -> str | None:
        clock = self._clock(dt)
        return None if clock is None else clock.name

    def fromutc(self, dt: datetime, /) -> datetime:
        if dt.tzinfo is not self:
            raise ValueError("fromutc: dt.tzinfo is not self")
        seconds = dt._seconds()
        if not self._moments or seconds > self._moments[-1]:
            clock, is_again = self._rest._known(seconds, dt.year)
        else:
            place = bisect_right(self._moments, seconds)
            clock = self._clocks[place]
            back = self._clocks[place - 1].offset - clock.offset if place else 0
            is_again = back > 0 and back > seconds - self._moments[place - 1]
        return (dt + clock.span).replace(fold=int(is_again))

    def __str__(self) -> str:
        return repr(self) if self._key is None else self._key

    def __repr__(self) -> str:
        if self._key is None:
            return f"zoneinfo.ZoneInfo.from_file({self._source})"
        return f"zoneinfo.ZoneInfo(key={self._key!r})"

def ZoneInfo(key: str) -> ZoneInfo:
    zone = _zones.get(key)
    if zone is None:
        zone = ZoneInfo.no_cache(key)
        _zones[key] = zone
    return zone

_zones: dict[str, ZoneInfo] = {}

# How much of each offset is for the summer. Files only say whether it is summer, so the time before or
# after it has to tell.
def _summers(chosen: list[int], offsets: list[int], is_summer: list[bool]) -> list[int]:
    found = [0] * len(offsets)
    for place in range(1, len(chosen)):
        kind = chosen[place]
        if not is_summer[kind] or found[kind]:
            continue
        for other in chosen[place - 1:place] + chosen[place + 1:place + 2]:
            if not is_summer[other] and not found[kind]:
                found[kind] = offsets[kind] - offsets[other]
    return [3600 if is_summer[kind] and not size else size for kind, size in enumerate(found)]
