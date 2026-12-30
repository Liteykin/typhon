# Addresses, dates and parameters as they are written in headers.
import datetime
import os
import random
from socket import gethostname as _own_name
import time
from collections.abc import Iterable
from email.charset import Charset
from typing import Any
from urllib.parse import quote as _percent, unquote as _from_percent

type _Date = tuple[int, int, int, int, int, int, int, int, int, int | None]
type _Value = str | tuple[str | None, str | None, str]

_DAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
_MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"]
_LONG_MONTHS = [
    "january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november",
    "december",
]
_ZONES = {
    "UT": 0, "UTC": 0, "GMT": 0, "Z": 0, "AST": -400, "ADT": -300, "EST": -500, "EDT": -400, "CST": -600, "CDT": -500,
    "MST": -700, "MDT": -600, "PST": -800, "PDT": -700,
}
_SPACES = " \t\r\n"
_SPECIALS = "()<>@,:;.\"[]"

def quote(str: str) -> str:
    return str.replace("\\", "\\\\").replace('"', '\\"')

def unquote(str: str) -> str:
    if len(str) > 1 and str[0] == '"' and str[-1] == '"':
        return str[1:-1].replace("\\\\", "\\").replace('\\"', '"')
    return str[1:-1] if len(str) > 1 and str[0] == "<" and str[-1] == ">" else str

# Reads a list of addresses. What isn't right gives strange addresses, but the same as in Python.
class _Addresses:
    def __init__(self, text: str) -> None:
        self._source = text
        self._spot = 0
        self._remarks: list[str] = []

    def all(self) -> list[tuple[str, str]]:
        found: list[tuple[str, str]] = []
        while self._spot < len(self._source):
            found.extend(self._address() or [("", "")])
        return found

    def _peek(self) -> str:
        return self._source[self._spot:self._spot + 1]

    # Goes past spaces, which it returns, and past remarks in parentheses.
    def _skip(self) -> str:
        spaces: list[str] = []
        while c := self._peek():
            if c == "(":
                self._remarks.append(self._enclosed(")", True))
                continue
            if c not in _SPACES:
                break
            if c in " \t":
                spaces.append(c)
            self._spot += 1
        return "".join(spaces)

    # What stands between a sign and the one that ends it.
    def _enclosed(self, end: str, has_remarks: bool) -> str:
        parts: list[str] = []
        self._spot += 1
        while c := self._peek():
            if c == end or c == "\r":
                self._spot += 1
                break
            if c == "(" and has_remarks:
                parts.append(self._enclosed(")", True))
                continue
            if c == "\\":
                self._spot += 1
                c = self._peek()
            parts.append(c)
            self._spot += 1
        return "".join(parts)

    def _atom(self, ends: str) -> str:
        start = self._spot
        while (c := self._peek()) and c not in ends:
            self._spot += 1
        return self._source[start:self._spot]

    def _phrase(self) -> list[str]:
        words: list[str] = []
        while c := self._peek():
            if c in _SPACES:
                self._spot += 1
            elif c == '"':
                words.append(self._enclosed('"', False))
            elif c == "(":
                self._remarks.append(self._enclosed(")", True))
            elif c in _SPECIALS and c != ".":
                break
            else:
                words.append(self._atom("()<>@,:;\"[]" + _SPACES))
        return words

    def _address(self) -> list[tuple[str, str]]:
        self._remarks = []
        self._skip()
        start = self._spot
        words = self._phrase()
        self._skip()
        c = self._peek()
        found: list[tuple[str, str]] = []
        if c != "" and c in ".@":
            # The name of a mailbox starts like the name of a person.
            self._spot = start
            address = self._mailbox()
            found.append((" ".join(self._remarks), address))
        elif c == ":":
            self._spot += 1
            while self._peek():
                self._skip()
                if self._peek() == ";":
                    self._spot += 1
                    break
                found.extend(self._address())
        elif c == "<":
            address = self._in_angles()
            remarks = f" ({" ".join(self._remarks)})" if self._remarks else ""
            found.append((" ".join(words) + remarks, address))
        elif words:
            found.append((" ".join(self._remarks), words[0]))
        elif c != "" and c in _SPECIALS:
            self._spot += 1
        self._skip()
        if self._peek() == ",":
            self._spot += 1
        return found

    def _in_angles(self) -> str:
        self._spot += 1
        self._skip()
        is_route = False
        while c := self._peek():
            if is_route:
                self._domain()
                is_route = False
            elif c == ">":
                self._spot += 1
                break
            elif c in "@:":
                self._spot += 1
                is_route = c == "@"
            else:
                address = self._mailbox()
                self._spot += 1
                return address
            self._skip()
        return ""

    def _mailbox(self) -> str:
        parts: list[str] = []
        self._skip()
        while c := self._peek():
            is_dot = c == "."
            if is_dot or c != '"' and c in _SPECIALS + _SPACES:
                if parts and parts[-1].isspace():
                    parts.pop()
                if not is_dot:
                    break
                parts.append(".")
                self._spot += 1
            elif c == '"':
                parts.append(f'"{quote(self._enclosed('"', False))}"')
            else:
                parts.append(self._atom(_SPECIALS + _SPACES))
            spaces = self._skip()
            if spaces and not is_dot:
                parts.append(spaces)
        if self._peek() != "@":
            return "".join(parts)
        self._spot += 1
        self._skip()
        domain = self._domain()
        return f"{"".join(parts)}@{domain}" if domain else ""

    def _domain(self) -> str:
        parts: list[str] = []
        while c := self._peek():
            if c in " \t":
                self._spot += 1
            elif c == "(":
                self._remarks.append(self._enclosed(")", True))
            elif c == "[":
                parts.append(f"[{self._enclosed("]", False)}]")
            elif c == ".":
                self._spot += 1
                parts.append(c)
            elif c == "@":
                # Nothing has two of these.
                return ""
            elif c in _SPECIALS + _SPACES:
                break
            else:
                parts.append(self._atom(_SPECIALS + _SPACES))
        return "".join(parts)

# The text without what is in quotes, which may have any signs in it.
def _without_quotes(text: str) -> str:
    if '"' not in text:
        return text
    parts: list[str] = []
    start = 0
    opened = -1
    is_escaped = False
    for at, c in enumerate(text):
        if is_escaped:
            is_escaped = False
        elif c == "\\":
            is_escaped = True
        elif c == '"' and opened < 0:
            opened = at
        elif c == '"':
            parts.append(text[start:opened])
            start = at + 1
            opened = -1
    return "".join([*parts, text[start:]])

def _is_balanced(text: str) -> bool:
    depth = 0
    is_escaped = False
    for c in _without_quotes(text):
        if is_escaped:
            is_escaped = False
        elif c == "\\":
            is_escaped = True
        elif c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth < 0:
                return False
    return depth == 0

def _checked_addresses(text: str) -> list[tuple[str, str]]:
    return [("", "") if "[" in pair[1] else pair for pair in _Addresses(text).all()]

def getaddresses(fieldvalues: Iterable[Any], *, strict: bool = True) -> list[tuple[str, str]]:
    values = [str(value) for value in fieldvalues]
    if not strict:
        return _Addresses(", ".join(values)).all()
    values = [value if _is_balanced(value) else "('', '')" for value in values]
    found = _checked_addresses(", ".join(values))
    count = sum([1 + _without_quotes(value).count(",") for value in values])
    return found if len(found) == count else [("", "")]

def parseaddr(addr: Any, *, strict: bool = True) -> tuple[str, str]:
    if not strict:
        found = _Addresses(str(addr)).all()
        return found[0] if found else ("", "")
    if isinstance(addr, list):
        addr = addr[0]
    if not isinstance(addr, str):
        return "", ""
    found = _checked_addresses(addr if _is_balanced(addr) else "('', '')")
    return found[0] if len(found) == 1 else ("", "")

def formataddr(pair: tuple[str | None, str], charset: str | Charset = "utf-8") -> str:
    name, address = pair
    address.encode("ascii")
    if not name:
        return address
    if not name.isascii():
        kind = Charset(charset) if isinstance(charset, str) else charset
        return f"{kind.header_encode(name)} <{address}>"
    if any([c in "][\\()<>@,:;\"." for c in name]):
        return f'"{quote(name)}" <{address}>'
    return f"{name} <{address}>"

def _number(text: str) -> int | None:
    try:
        return int(text)
    except ValueError:
        return None

def _month(text: str) -> int:
    name = text.lower()
    if name in _LONG_MONTHS:
        return _LONG_MONTHS.index(name) + 1
    return [month.lower() for month in _MONTHS].index(name) + 1 if name.title() in _MONTHS else 0

# The parts of a date, the last of which is the distance to UTC in seconds if it is known.
def _parts_of_date(data: str) -> _Date | None:
    parts = data.split()
    if not parts:
        return None
    if parts[0][-1] == "," or parts[0].title() in _DAYS and parts[0].isascii():
        parts.pop(0)
    else:
        parts[0] = parts[0].rpartition(",")[2]
    if len(parts) == 3 and parts[0].count("-") == 2:
        parts = parts[0].split("-") + parts[1:]
    if len(parts) == 4:
        clock = parts[3]
        at = clock.find("+") if "+" in clock else clock.find("-")
        parts = [*parts[:3], clock[:at], clock[at:]] if at > 0 else [*parts, ""]
    if len(parts) < 5:
        return None
    day, name, year, clock, zone = parts[0], parts[1], parts[2], parts[3], parts[4]
    if not day or not name or not year:
        return None
    month = _month(name)
    if month == 0:
        month = _month(day)
        day = name.lower()
        if month == 0:
            return None
    day = day.removesuffix(",")
    if year.find(":") > 0:
        year, clock = clock, year
    if year[-1:] == ",":
        year = year[:-1]
        if not year:
            return None
    if not year[:1].isdigit():
        year, zone = zone, year
    clock = clock.removesuffix(",")
    pieces = clock.split(":")
    if len(pieces) == 1 and "." in clock:
        pieces = clock.split(".")
    if len(pieces) not in (2, 3):
        return None
    numbers = [_number(text) for text in [year, day, *pieces]]
    found = [number for number in numbers if number is not None]
    if len(found) < len(numbers):
        return None
    second = found[4] if len(found) == 5 else 0
    if found[0] < 100:
        found[0] += 1900 if found[0] > 68 else 2000
    offset = _ZONES.get(zone.upper())
    if offset is None:
        offset = _number(zone)
        if offset == 0 and zone[:1] == "-":
            offset = None
    if offset:
        size = abs(offset)
        seconds = size // 100 * 3600 + size % 100 * 60
        offset = seconds if offset > 0 else -seconds
    return found[0], month, found[1], found[2], found[3], second, 0, 1, -1, offset

def parsedate_tz(data: str | None) -> tuple[int, int, int, int, int, int, int, int, int, int] | None:
    parts = _parts_of_date(data or "")
    return None if parts is None else (*parts[:9], parts[9] or 0)

def parsedate(data: str | None) -> tuple[int, int, int, int, int, int, int, int, int] | None:
    parts = _parts_of_date(data or "")
    return None if parts is None else parts[:9]

def parsedate_to_datetime(data: str) -> datetime.datetime:
    parts = _parts_of_date(data)
    if parts is None:
        raise ValueError(f'Invalid date value or format "{data}"')
    year, month, day, hour, minute, second, _, _, _, offset = parts
    if offset is None:
        return datetime.datetime(year, month, day, hour, minute, second)
    zone = datetime.timezone(datetime.timedelta(seconds=offset))
    return datetime.datetime(year, month, day, hour, minute, second, tzinfo=zone)

def mktime_tz(data: _Date) -> int | float:
    year, month, day, hour, minute, second, _, _, _, offset = data
    if offset is None:
        return time.mktime((year, month, day, hour, minute, second, data[6], data[7], -1))
    days = datetime.date(year, month, 1).toordinal() - 719163 + day - 1
    return ((days * 24 + hour) * 60 + minute) * 60 + second - offset

def format_datetime(dt: datetime.datetime, usegmt: bool = False) -> str:
    if usegmt:
        if dt.tzinfo is None or dt.tzinfo != datetime.timezone.utc:
            raise ValueError("usegmt option requires a UTC datetime")
        zone = "GMT"
    else:
        zone = "-0000" if dt.tzinfo is None else dt.strftime("%z")
    clock = f"{dt.hour:02d}:{dt.minute:02d}:{dt.second:02d}"
    return f"{_DAYS[dt.weekday()]}, {dt.day:02d} {_MONTHS[dt.month - 1]} {dt.year:04d} {clock} {zone}"

def formatdate(timeval: float | None = None, localtime: bool = False, usegmt: bool = False) -> str:
    at = datetime.datetime.fromtimestamp(time.time() if timeval is None else timeval, datetime.timezone.utc)
    if localtime:
        return format_datetime(at.astimezone())
    return format_datetime(at if usegmt else at.replace(tzinfo=None), usegmt)

def localtime(dt: datetime.datetime | None = None) -> datetime.datetime:
    return (datetime.datetime.now() if dt is None else dt).astimezone()

def make_msgid(idstring: str | None = None, domain: str | None = None) -> str:
    own = "" if idstring is None else "." + idstring
    place = _own_name() if domain is None else domain
    return f"<{int(time.time() * 100)}.{os.getpid()}.{random.getrandbits(64)}{own}@{place}>"

def encode_rfc2231(s: str, charset: str | None = None, language: str | None = None) -> str:
    text = _percent(s, safe="", encoding=charset or "ascii")
    return text if charset is None and language is None else f"{charset}'{language or ""}'{text}"

def decode_rfc2231(s: str) -> tuple[str | None, str | None, str] | list[str]:
    parts = s.split("'", 2)
    if len(parts) < 3:
        return None, None, s
    return parts

def decode_params(params: list[tuple[str, str]]) -> list[tuple[str, _Value]]:
    found: list[tuple[str, _Value]] = [params[0]]
    # The pieces of values that are written in several, with their numbers.
    pieces: dict[str, list[tuple[int, str, bool]]] = {}
    for name, value in params[1:]:
        text = unquote(value)
        key, star, rest = name.partition("*")
        number = rest.removesuffix("*")
        is_piece = star != "" and (rest == "" or number.isdecimal() and number.isascii())
        if is_piece and key.isascii() and key.replace("_", "a").isalnum():
            pieces.setdefault(key, []).append((int(number) if number else -1, text, name[-1] == "*"))
        else:
            found.append((name, f'"{quote(text)}"'))
    for name, parts in pieces.items():
        if any([part[0] == 0 for part in parts]):
            parts = [part for part in parts if part[0] >= 0]
        parts = sorted(parts, key=lambda part: max(part[0], 0))
        is_encoded = any([part[2] for part in parts])
        value = quote("".join([_from_percent(text, "latin-1") if code else text for _, text, code in parts]))
        if not is_encoded:
            found.append((name, f'"{value}"'))
            continue
        charset, mark, more = value.partition("'")
        language, second, text = more.partition("'")
        if second:
            found.append((name, (charset, language, f'"{text}"')))
        else:
            found.append((name, (None, None, f'"{value}"')))
    return found

def collapse_rfc2231_value(value: _Value, errors: str = "replace", fallback_charset: str = "us-ascii") -> str:
    if isinstance(value, str):
        return unquote(value)
    charset, _, text = value
    try:
        return text.encode("raw-unicode-escape").decode(fallback_charset if charset is None else charset, errors)
    except LookupError:
        return unquote(text)
