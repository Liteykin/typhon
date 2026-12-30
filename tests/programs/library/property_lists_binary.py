"""Binary property lists: every kind of value, what is refused, and files that are broken."""

import datetime
import io
import plistlib
import struct
from collections.abc import Callable
from datetime import timedelta, timezone
from plistlib import FMT_BINARY, FMT_XML, UID, dumps, loads
from typing import Any


def show(work: Callable[[], object]) -> None:
    try:
        print("ok", work())
    except Exception as error:
        print(type(error).__name__, error)


def binary(value: object) -> bytes:
    return dumps(value, fmt=FMT_BINARY)


when = datetime.datetime(2020, 1, 2, 3, 4, 5, 678)
values: dict[str, object] = {
    "s": "a<b>&\"é", "i": 5, "n": -3, "f": 1.5, "t": True, "o": False, "b": b"abc" * 30, "d": when,
    "l": [1, [], {}], "tu": (1, 2), "dd": {"z": 1, "a": 2}, "ba": bytearray(b"x"), "big": 2**63, "e": "",
    "inf": float("inf"), "ff": 1e100, "none": None, "u": UID(5),
}
print(binary(values))
print(loads(binary(values)))
print(dumps(values, fmt=FMT_BINARY, sort_keys=False)[:80])

once = [1]
print(binary([once, once, "a", "a", 1, 1, 1.0, True]))
print(loads(binary([once, once, "a", "a", 1, 1, 1.0, True])))
print(binary([
    "é", "\U0001f600" * 20, b"x" * 20, list(range(20)), 255, 256, 65535, 65536, 2**32, 2**63, -1, 0.0,
    datetime.datetime(1999, 1, 1), UID(1), UID(300), UID(70000), UID(2**33),
]))
print(binary([1.0, 1, True]), binary(["x" * 300])[:20], len(binary([str(i) for i in range(300)])))
print(binary([0.0, -0.0]), binary((1, (1,))), binary(bytearray(b"abc")), binary([when.replace(microsecond=999999)]))
many = [f"item {number}" for number in range(70000)]
print(len(binary(many)), loads(binary(many)) == many)

endless: list[object] = []
endless.append(endless)
print(binary(endless))
show(lambda: binary(2**64))
show(lambda: binary(-(2**63) - 1))
show(lambda: binary([1, 2**64]))

there = timezone(timedelta(hours=2))
aware = datetime.datetime(2020, 1, 2, 3, 4, 5, tzinfo=there)
show(lambda: binary(aware))
show(lambda: dumps(aware, fmt=FMT_BINARY, aware_datetime=True))
show(lambda: loads(dumps(aware, fmt=FMT_BINARY, aware_datetime=True), aware_datetime=True))


def file_of(value: bytes) -> bytes:
    return b"bplist00" + value + b"\x08" + struct.pack(">6xBBQQQ", 1, 1, 1, 0, 8 + len(value))


for data in [
    b"bplist01" + b"\0" * 40, b"bplist00" + b"\0" * 32, b"bplist00" + b"\0" * 31, b"bplist00",
    b"bplist00\x09\x08" + struct.pack(">6xBBQQQ", 1, 1, 1, 0, 9),
    b"bplist00\x09\x08" + struct.pack(">6xBBQQQ", 1, 1, 1, 5, 9),
    b"bplist00\x09\x08" + struct.pack(">6xBBQQQ", 1, 1, 2**63, 0, 9),
    b"bplist00\x09\x20" + struct.pack(">6xBBQQQ", 1, 1, 1, 0, 9),
    b"bplist00\x09\x08" + struct.pack(">6xBBQQQ", 0, 1, 1, 0, 9),
    b"bplist00\x09\x08" + struct.pack(">6xBBQQQ", 1, 0, 1, 0, 9),
]:
    print(data)
    show(lambda: loads(data))

pieces = [
    b"\0", b"\x08", b"\x09", b"\x0f", b"\x01", b"\x10\x05", b"\x11\x01\x02", b"\x12\0\0\0\5",
    b"\x13" + b"\xff" * 8, b"\x14" + b"\xff" * 16, b"\x15" + b"\x01" * 32, b"\x17\x01",
    b"\x22" + struct.pack(">f", 1.5), b"\x23" + struct.pack(">d", 1.1), b"\x21\0\0",
    b"\x33" + struct.pack(">d", 1.5), b"\x33" + struct.pack(">d", 1e300), b"\x33" + struct.pack(">d", float("nan")),
    b"\x32" + struct.pack(">f", 1.5), b"\x42ab", b"\x4f\x10\x02ab", b"\x4f\x20\x02ab", b"\x45ab", b"\x52ab",
    b"\x52a\xff", b"\x55ab", b"\x61\0a", b"\x61\xd8\0", b"\x72ab", b"\x80\x05", b"\x81\x05\x01",
    b"\x8f" + b"\1" * 16, b"\xa0", b"\xa1\0", b"\xa1\5", b"\xb0", b"\xc1\0", b"\xd0", b"\xd1\0\0", b"\xe0",
    b"\x4f\x13" + b"\xff" * 8,
]
for piece in pieces:
    print(piece)
    show(lambda: loads(file_of(piece)))
show(lambda: loads(file_of(b"\x33" + struct.pack(">d", 1.5)), aware_datetime=True))

good = binary({"a": [1, 2.5, "x"], "b": b"q"})
show(lambda: plistlib.load(io.BytesIO(good)))
show(lambda: plistlib.load(io.BytesIO(good), fmt=FMT_BINARY))
show(lambda: loads(bytearray(good)))
show(lambda: loads(good[:-1]))
show(lambda: loads(good, fmt=FMT_XML))

target = io.BytesIO(b"xx")
target.seek(2)
plistlib.dump([1], target, fmt=FMT_BINARY)
print(target.getvalue())


def broken_bytes() -> None:
    try:
        plistlib.loads("text", fmt=plistlib.FMT_BINARY)
    except TypeError as error:
        print(error)
    for wide in ("utf-16", "utf-16-le", "utf-16-be", "utf-8-sig"):
        text = "<?xml version='1.0' encoding='utf-16'?><plist><integer>5</integer></plist>".replace(
            "utf-16", wide if wide != "utf-8-sig" else "utf-8",
        )
        start = {"utf-16-le": b"\xff\xfe", "utf-16-be": b"\xfe\xff"}.get(wide, b"")
        try:
            print(wide, plistlib.loads(start + text.encode(wide)))
        except (plistlib.InvalidFileException, ValueError, LookupError) as error:
            print(wide, type(error).__name__, error)
    for kind in (plistlib.FMT_XML, plistlib.FMT_BINARY):
        try:
            print(plistlib.dumps({"a": {1, 2}}, fmt=kind))
        except TypeError as error:
            print(error)
    good = plistlib.dumps([1, 2.5, "x" * 20, b"yy", plistlib.UID(5)], fmt=plistlib.FMT_BINARY)
    kinds: dict[str, int] = {}
    for at in range(len(good)):
        for value in (0, 0x4F, 0xFF):
            broken = bytearray(good)
            broken[at] = value
            try:
                answer = "fine" if plistlib.loads(bytes(broken)) else "empty"
            except Exception as error:
                answer = type(error).__name__
            kinds[answer] = kinds.get(answer, 0) + 1
    print(sorted(kinds.items()))


broken_bytes()


def other_types() -> None:
    number: dict[str, Any] = {"a": 1j}
    nothing: dict[str, Any] = {"a": [None]}
    several: dict[str, Any] = {"a": {1, 2}}
    for value in (number, nothing, several):
        show(lambda: dumps(value, fmt=FMT_BINARY))
        show(lambda: dumps(value))


other_types()
