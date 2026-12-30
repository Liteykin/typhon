# Property lists, the files that Apple keeps settings in, as XML and in their binary form.
from binascii import a2b_base64, b2a_base64
from builtins.bytes import _bytes_decode, _bytes_startswith, _bytes_find, _str_encode
from builtins.expat import _Broken, _Entity, _Reader
from datetime import UTC, datetime, timedelta
from enum import Enum
from io import BufferedIOBase
from pyexpat import _expat_error
from typing import Any, Callable, Iterator, final
def RefuseLater(allowed: bool, text: str) -> None: ...
def StructReadFloat(data: bytes, at: int, size: int, is_little: int) -> float: ...
def StructWriteFloat(to: bytearray, at: int, size: int, is_little: int, value: float) -> int: ...

class PlistFormat(Enum):
    FMT_XML = 1
    FMT_BINARY = 2

FMT_XML = PlistFormat.FMT_XML
FMT_BINARY = PlistFormat.FMT_BINARY

class InvalidFileException(ValueError):
    __module__ = "plistlib"

    def __init__(self, message: str = "Invalid file") -> None:
        super().__init__(message)

class UID:
    __module__ = "plistlib"

    def __init__(self, data: int) -> None:
        if data >= 1 << 64:
            raise ValueError("UIDs cannot be >= 2**64")
        if data < 0:
            raise ValueError("UIDs must be positive")
        self.data = data

    def __index__(self) -> int:
        return self.data

    def __repr__(self) -> str:
        return f"UID({self.data})"

    def __eq__(self, other: object) -> bool:
        return isinstance(other, UID) and self.data == other.data

    def __hash__(self) -> int:
        return hash(self.data)

def load(
    fp: BufferedIOBase,
    *,
    fmt: PlistFormat | None = None,
    dict_type: Callable[[], dict[str, Any]] | None = None,
    aware_datetime: bool = False,
) -> Any:
    fp.seek(0)
    return loads(fp.read(), fmt=fmt, dict_type=dict_type, aware_datetime=aware_datetime)

def loads(
    value: str | bytes | bytearray,
    *,
    fmt: PlistFormat | None = None,
    dict_type: Callable[[], dict[str, Any]] | None = None,
    aware_datetime: bool = False,
) -> Any:
    RefuseLater(dict_type is None, "another type for the dictionaries of a property list")
    if isinstance(value, str):
        if fmt is PlistFormat.FMT_BINARY:
            raise TypeError("value must be bytes-like object when fmt is FMT_BINARY")
        return _read_xml(value.encode(), "utf-8", aware_datetime)
    data = bytes(value)
    if fmt is None:
        if data[:8] == b"bplist00":
            fmt = PlistFormat.FMT_BINARY
        elif _is_xml(data[:32]):
            fmt = PlistFormat.FMT_XML
        else:
            raise InvalidFileException()
    if fmt is PlistFormat.FMT_XML:
        return _read_xml(data, None, aware_datetime)
    return _BinaryReader(data, aware_datetime)._read()

def dump(
    value: Any,
    fp: BufferedIOBase,
    *,
    fmt: PlistFormat = FMT_XML,
    sort_keys: bool = True,
    skipkeys: bool = False,
    aware_datetime: bool = False,
) -> None:
    if fmt is PlistFormat.FMT_XML:
        writer = _XmlWriter(sort_keys, skipkeys, aware_datetime)
        writer._write(value)
        fp.write(b"\n".join(writer._lines + [b"</plist>", b""]))
    else:
        fp.write(_BinaryWriter(sort_keys, skipkeys, aware_datetime)._written(value, fp.tell()))

def dumps(
    value: Any,
    *,
    fmt: PlistFormat = FMT_XML,
    skipkeys: bool = False,
    aware_datetime: bool = False,
    sort_keys: bool = True,
) -> bytes:
    if fmt is PlistFormat.FMT_XML:
        writer = _XmlWriter(sort_keys, skipkeys, aware_datetime)
        writer._write(value)
        return b"\n".join(writer._lines + [b"</plist>", b""])
    return _BinaryWriter(sort_keys, skipkeys, aware_datetime)._written(value, 0)

def _is_xml(header: bytes) -> bool:
    for start in ("<?xml", "<plist"):
        if header.startswith(start.encode()) or header.startswith(b"\xef\xbb\xbf" + start.encode()):
            return True
        if header.startswith(b"\xff\xfe" + start.encode("utf-16-le")):
            return True
        if header.startswith(b"\xfe\xff" + start.encode("utf-16-be")):
            return True
    return False

def _read_xml(data: bytes, encoding: str | None, is_aware: bool) -> Any:
    reader = _PlistReader(encoding, is_aware)
    try:
        reader._feed_bytes(data, True)
    except _Broken as broken:
        raise _expat_error(reader, broken.code) from None
    return reader._root

# A dictionary or a list whose end hasn't come yet.
@final
class _Open:
    def __init__(self, table: dict[str, Any] | None, items: list[Any] | None) -> None:
        self._table = table
        self._items = items

@final
class _PlistReader(_Reader):
    def __init__(self, encoding: str | None, is_aware: bool) -> None:
        super().__init__(encoding, None)
        self._is_aware = is_aware
        self._open: list[_Open] = []
        self._keys: list[str | None] = []
        self._key: str | None = None
        self._root: Any = None
        self._parts: list[str] = []

    def _declares_entity(self, entity: _Entity) -> bool:
        raise InvalidFileException("XML entity declarations are not supported in plist files")

    def _text(self, text: str) -> bool:
        self._parts.append(text)
        return True

    def _opens(self, name: str, attributes: list[tuple[str, str]], specified: int) -> bool:
        self._parts = []
        if name == "dict":
            table: dict[str, Any] = {}
            self._add(table)
            self._open.append(_Open(table, None))
        elif name == "array":
            items: list[Any] = []
            self._add(items)
            self._open.append(_Open(None, items))
        return True

    def _closes(self, name: str) -> bool:
        if name == "dict":
            if self._key:
                raise ValueError(f"missing value for key '{self._key}' at line {self._where()[0]}")
            self._open.pop()
        elif name == "array":
            self._open.pop()
        elif name == "key":
            if self._key or self._open[-1]._table is None:
                raise ValueError(f"unexpected key at line {self._where()[0]}")
            self._key = self._said()
        elif name == "string":
            self._add(self._said())
        elif name == "true":
            self._add(True)
        elif name == "false":
            self._add(False)
        elif name == "integer":
            text = self._said()
            self._add(int(text, 16) if text.startswith(("0x", "0X")) else int(text))
        elif name == "real":
            self._add(float(self._said()))
        elif name == "data":
            self._add(a2b_base64(self._said().encode()))
        elif name == "date":
            self._add(_time_of(self._said(), self._is_aware))
        return True

    def _said(self) -> str:
        text = "".join(self._parts)
        self._parts = []
        return text

    def _add(self, value: Any) -> None:
        if self._key is None and not self._open:
            self._root = value
            return
        last = self._open[-1]
        if self._key is not None and last._table is not None:
            last._table[self._key] = value
            self._key = None
        elif self._key is None and last._items is not None:
            last._items.append(value)
        else:
            raise ValueError(f"unexpected element at line {self._where()[0]}")

# Reads "2024-01-02T03:04:05Z", in which everything after the year can be missing.
def _time_of(text: str, is_aware: bool) -> datetime:
    marks, numbers = "-", [0, 0, 0, 0, 0, 0]
    at, count = 0, 0
    for size, mark in ((4, ""), (2, "-"), (2, "-"), (2, "T"), (2, ":"), (2, ":")):
        if not text.startswith(mark, at):
            break
        digits = text[at + len(mark):at + len(mark) + size]
        if len(digits) < size or not (digits.isascii() and digits.isdigit()):
            break
        numbers[count] = int(digits)
        count += 1
        at += len(mark) + size
    if count == 0 or not text.startswith("Z", at):
        raise AttributeError("'NoneType' object has no attribute 'groupdict'")
    if count < 3:
        missing = "'month' (pos 2)" if count == 1 else "'day' (pos 3)"
        raise TypeError(f"datetime() missing required argument {missing}")
    year, month, day, hour, minute, second = numbers
    return datetime(year, month, day, hour, minute, second, tzinfo=UTC if is_aware else None)

# The items of a dictionary, whose keys have to be texts. To sort them, Python looks at all keys
# first.
def _items(value: Any, is_sorted: bool, skips: bool) -> Iterator[tuple[str, Any]]:
    kept: list[tuple[str, Any]] = []
    if isinstance(value, dict):
        for key, item in value.items():
            if isinstance(key, str):
                if is_sorted:
                    kept.append((key, item))
                else:
                    yield key, item
            elif not skips:
                raise TypeError("keys must be strings")
    kept.sort(key=lambda pair: pair[0])
    yield from kept

@final
class _XmlWriter:
    def __init__(self, is_sorted: bool, skips: bool, is_aware: bool) -> None:
        self._is_sorted = is_sorted
        self._skips = skips
        self._is_aware = is_aware
        self._indent = b""
        self._lines = [
            b'<?xml version="1.0" encoding="UTF-8"?>',
            b'<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" '
            b'"http://www.apple.com/DTDs/PropertyList-1.0.dtd">',
            b'<plist version="1.0">',
        ]

    def _put(self, line: str) -> None:
        self._lines.append(self._indent + line.encode())

    def _put_text(self, name: str, text: str) -> None:
        for letter in text:
            if letter < " " and letter not in "\t\n\r":
                raise ValueError("strings can't contain control characters; use bytes instead")
        text = text.replace("\r\n", "\n").replace("\r", "\n")
        text = text.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
        self._put(f"<{name}>{text}</{name}>")

    def _write(self, value: Any) -> None:
        if isinstance(value, str):
            self._put_text("string", str(value))
        elif value is True:
            self._put("<true/>")
        elif value is False:
            self._put("<false/>")
        elif isinstance(value, int):
            number = int(value)
            if not -(1 << 63) <= number < 1 << 64:
                raise OverflowError(number)
            self._put(f"<integer>{number}</integer>")
        elif isinstance(value, float):
            self._put(f"<real>{value!r}</real>")
        elif isinstance(value, dict):
            if not value:
                return self._put("<dict/>")
            self._put("<dict>")
            outer, self._indent = self._indent, self._indent + b"\t"
            for key, item in _items(value, self._is_sorted, self._skips):
                self._put_text("key", key)
                self._write(item)
            self._indent = outer
            self._put("</dict>")
        elif isinstance(value, (bytes, bytearray)):
            self._write_data(bytes(value))
        elif isinstance(value, datetime):
            when = value.astimezone(UTC) if self._is_aware else value
            self._put(
                f"<date>{when.year:04}-{when.month:02}-{when.day:02}"
                f"T{when.hour:02}:{when.minute:02}:{when.second:02}Z</date>"
            )
        elif isinstance(value, (tuple, list)):
            if not value:
                return self._put("<array/>")
            self._put("<array>")
            outer, self._indent = self._indent, self._indent + b"\t"
            for item in value:
                self._write(item)
            self._indent = outer
            self._put("</array>")
        else:
            raise TypeError(f"unsupported type: {_shown_type(value)}")

    def _write_data(self, data: bytes) -> None:
        self._put("<data>")
        size = max(16, 76 - 8 * len(self._indent)) // 4 * 3
        for start in range(0, len(data), size):
            self._lines.append(self._indent + b2a_base64(data[start:start + size], newline=False))
        self._put("</data>")

def _shown_type(value: Any) -> str:
    name = type(value).__name__
    if isinstance(value, UID):
        return "<class 'plistlib.UID'>"
    RefuseLater(
        name in ("NoneType", "complex", "set", "frozenset", "range", "memoryview", "slice", "type"),
        "the text of this type in the message of an exception",
    )
    return f"<class '{name}'>"

def _identity(value: Any) -> int:
    if isinstance(value, dict):
        return id(value)
    if isinstance(value, list):
        return id(value)
    if isinstance(value, bytearray):
        return id(value)
    if isinstance(value, UID):
        return id(value)
    if value is not None:
        raise TypeError(value)
    return 0

# How many bytes the numbers of so many things need.
def _width_for(count: int) -> int:
    return 1 if count < 1 << 8 else 2 if count < 1 << 16 else 4 if count < 1 << 32 else 8

@final
class _BinaryWriter:
    def __init__(self, is_sorted: bool, skips: bool, is_aware: bool) -> None:
        self._is_sorted = is_sorted
        self._skips = skips
        self._is_aware = is_aware
        self._all: list[Any] = []
        # Where a value is that is there already. The same number has another place for each type.
        self._texts: dict[tuple[str, str], int] = {}
        self._numbers: dict[tuple[str, int], int] = {}
        self._floats: dict[tuple[str, float], int] = {}
        self._bytes: dict[bytes, int] = {}
        self._times: dict[datetime, int] = {}
        self._tuples: dict[str, int] = {}
        self._others: dict[int, int] = {}
        self._width = 1
        self._out = bytearray()

    def _written(self, value: Any, start: int) -> bytes:
        self._collect(value)
        count = len(self._all)
        self._width = _width_for(count)
        self._out += b"bplist00"
        places: list[int] = []
        for one in self._all:
            places.append(start + len(self._out))
            self._write(one)
        table = start + len(self._out)
        width = _width_for(table)
        for place in places:
            self._out += place.to_bytes(width, "big")
        self._out += bytes((0, 0, 0, 0, 0, 0, width, self._width))
        for number in (count, self._place(value), table):
            self._out += number.to_bytes(8, "big")
        return bytes(self._out)

    # The place of a value, or -1. A new one gets `new` as its place.
    def _place(self, value: Any, new: int = -1) -> int:
        found = -1
        kind = type(value).__name__
        if isinstance(value, str):
            text = str(value)
            found = self._texts.get((kind, text), -1)
            if found < 0 <= new:
                self._texts[kind, text] = new
        elif isinstance(value, int):
            found = self._numbers.get((kind, int(value)), -1)
            if found < 0 <= new:
                self._numbers[kind, int(value)] = new
        elif isinstance(value, float):
            RefuseLater(value == value, "`nan` in a binary property list")
            found = self._floats.get((kind, float(value)), -1)
            if found < 0 <= new:
                self._floats[kind, float(value)] = new
        elif isinstance(value, bytes):
            found = self._bytes.get(value, -1)
            if found < 0 <= new:
                self._bytes[value] = new
        elif isinstance(value, datetime):
            found = self._times.get(value, -1)
            if found < 0 <= new:
                self._times[value] = new
        elif isinstance(value, tuple):
            text = repr(value)
            RefuseLater(new < 0 or text not in self._tuples, "the same tuple twice in a binary property list")
            found = self._tuples.get(text, -1)
            if found < 0 <= new:
                self._tuples[text] = new
        else:
            number = _identity(value)
            found = self._others.get(number, -1)
            if found < 0 <= new:
                self._others[number] = new
        return found

    def _collect(self, value: Any) -> None:
        if self._place(value, len(self._all)) >= 0:
            return
        self._all.append(value)
        if isinstance(value, dict):
            items = list(_items(value, self._is_sorted, self._skips))
            for key, _ in items:
                self._collect(key)
            for _, item in items:
                self._collect(item)
        elif isinstance(value, (list, tuple)):
            for item in value:
                self._collect(item)

    def _put_size(self, kind: int, size: int) -> None:
        if size < 15:
            self._out.append(kind | size)
        else:
            self._out.append(kind | 15)
            width = _width_for(size)
            self._out.append(0x10 | width.bit_length() - 1)
            self._out += size.to_bytes(width, "big")

    def _put_places(self, values: list[Any]) -> None:
        for value in values:
            self._out += self._place(value).to_bytes(self._width, "big")

    def _write(self, value: Any) -> None:
        out = self._out
        if value is None:
            out.append(0)
        elif value is False:
            out.append(8)
        elif value is True:
            out.append(9)
        elif isinstance(value, int):
            number = int(value)
            if not -(1 << 63) <= number < 1 << 64:
                raise OverflowError(number)
            width = 8 if number < 0 else 16 if number >= 1 << 63 else _width_for(number)
            out.append(0x10 | width.bit_length() - 1)
            out += number.to_bytes(width, "big", signed=number < 0)
        elif isinstance(value, float):
            self._put_float(0x23, value)
        elif isinstance(value, datetime):
            if self._is_aware:
                self._put_float(0x33, (value.astimezone(UTC) - datetime(2001, 1, 1, tzinfo=UTC)).total_seconds())
            else:
                self._put_float(0x33, (value - datetime(2001, 1, 1)).total_seconds())
        elif isinstance(value, (bytes, bytearray)):
            self._put_size(0x40, len(value))
            out += bytes(value)
        elif isinstance(value, str):
            if value.isascii():
                self._put_size(0x50, len(value))
                out += value.encode()
            else:
                data = value.encode("utf-16-be")
                self._put_size(0x60, len(data) // 2)
                out += data
        elif isinstance(value, UID):
            width = _width_for(value.data)
            out.append(0x80 | width - 1)
            out += value.data.to_bytes(width, "big")
        elif isinstance(value, dict):
            items = list(_items(value, self._is_sorted, self._skips))
            self._put_size(0xD0, len(items))
            for key, _ in items:
                self._out += self._place(key).to_bytes(self._width, "big")
            self._put_places([item for _, item in items])
        elif isinstance(value, (list, tuple)):
            self._put_size(0xA0, len(value))
            self._put_places(list(value))
        else:
            raise TypeError(value)

    def _put_float(self, kind: int, value: float) -> None:
        self._out.append(kind)
        self._out += bytes(8)
        StructWriteFloat(self._out, len(self._out) - 8, 8, 0, value)

@final
class _BinaryReader:
    def __init__(self, data: bytes, is_aware: bool) -> None:
        self._data = data
        self._is_aware = is_aware
        self._width = 1
        self._places: list[int] = []
        self._found: list[Any] = []
        self._is_found: list[bool] = []

    def _read(self) -> Any:
        try:
            end = self._data[-32:]
            if len(end) != 32:
                raise InvalidFileException()
            width, self._width = end[6], end[7]
            count, top, table = [int.from_bytes(end[at:at + 8], "big") for at in (8, 16, 24)]
            if width == 0 or len(self._data) - table < count * width:
                raise InvalidFileException()
            self._places = [
                int.from_bytes(self._data[at:at + width], "big") for at in range(table, table + count * width, width)
            ]
            self._found = [None] * count
            self._is_found = [False] * count
            return self._value(top)
        except (IndexError, OverflowError, ValueError):
            raise InvalidFileException() from None

    def _size(self, at: int, low: int) -> tuple[int, int]:
        if low < 15:
            return low, at
        width = 1 << (self._data[at] & 3)
        if at + 1 + width > len(self._data):
            raise InvalidFileException()
        return int.from_bytes(self._data[at + 1:at + 1 + width], "big"), at + 1 + width

    def _bytes(self, at: int, size: int) -> bytes:
        data = self._data[at:at + size]
        if len(data) != size:
            raise InvalidFileException()
        return data

    def _values(self, at: int, count: int) -> list[Any]:
        width = self._width
        if width == 0:
            raise InvalidFileException()
        data = self._bytes(at, count * width)
        return [self._value(int.from_bytes(data[at:at + width], "big")) for at in range(0, count * width, width)]

    def _value(self, number: int) -> Any:
        if self._is_found[number]:
            return self._found[number]
        at = self._places[number]
        token = self._data[at]
        at += 1
        kind, low = token & 0xF0, token & 15
        value: Any = None
        if token == 0:
            pass
        elif token == 8:
            value = False
        elif token == 9:
            value = True
        elif token == 15:
            value = b""
        elif kind == 0x10:
            value = int.from_bytes(self._data[at:at + (1 << low)], "big", signed=low >= 3)
        elif token == 0x22:
            value = StructReadFloat(self._bytes(at, 4), 0, 4, 0)
        elif token == 0x23:
            value = StructReadFloat(self._bytes(at, 8), 0, 8, 0)
        elif token == 0x33:
            seconds = timedelta(seconds=StructReadFloat(self._bytes(at, 8), 0, 8, 0))
            value = datetime(2001, 1, 1, tzinfo=UTC if self._is_aware else None) + seconds
        elif kind == 0x40:
            size, at = self._size(at, low)
            value = self._bytes(at, size)
        elif kind == 0x50:
            size, at = self._size(at, low)
            value = self._bytes(at, size).decode("ascii")
        elif kind == 0x60:
            size, at = self._size(at, low)
            value = self._bytes(at, size * 2).decode("utf-16-be")
        elif kind == 0x80:
            value = UID(int.from_bytes(self._data[at:at + 1 + low], "big"))
        elif kind == 0xA0:
            size, at = self._size(at, low)
            items: list[Any] = []
            self._keep(number, items)
            items.extend(self._values(at, size))
            return items
        elif kind == 0xD0:
            size, at = self._size(at, low)
            table: dict[str, Any] = {}
            self._keep(number, table)
            keys = self._values(at, size)
            for key, one in zip(keys, self._values(at + size * self._width, size)):
                if isinstance(key, (list, dict)):
                    raise InvalidFileException()
                RefuseLater(isinstance(key, str), "a key that isn't a text in a property list")
                table[str(key)] = one
            return table
        else:
            raise InvalidFileException()
        self._keep(number, value)
        return value

    def _keep(self, number: int, value: Any) -> None:
        self._found[number] = value
        self._is_found[number] = True
