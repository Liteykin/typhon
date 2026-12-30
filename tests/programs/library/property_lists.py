"""Property lists as XML: every kind of value, what is refused, and files that are broken."""

import io
import plistlib
from collections.abc import Callable
from datetime import datetime, timedelta, timezone
from enum import IntEnum
from plistlib import FMT_BINARY, FMT_XML, UID, dumps, loads


def show(work: Callable[[], object]) -> None:
    try:
        print("ok", work())
    except Exception as error:
        print(type(error).__name__, error)


class Level(IntEnum):
    LOW = 1


class Word(str):
    pass


values: dict[str, object] = {
    "s": "a<b>&\"é", "i": 5, "n": -3, "f": 1.5, "t": True, "o": False, "b": b"abc" * 30,
    "d": datetime(2020, 1, 2, 3, 4, 5, 678), "l": [1, [], {}], "tu": (1, 2), "dd": {"z": 1, "a": 2},
    "ba": bytearray(b"x"), "big": 2**63, "e": "", "nan": float("nan"), "inf": float("inf"), "ff": 1e100,
}
print(dumps(values).decode())
print(dumps(values, sort_keys=False)[:400])
print(loads(dumps(values)))
print(dumps({}), dumps([]), dumps({"a": {}}), dumps(b""), dumps([b""]), dumps("a\r\nb\rc\td"))
print(dumps({"k": b"a" * 100, "l": [[b"b" * 60]]}).decode())
print(dumps([Word("a"), Level.LOW, "\u2028\U0001f600", -0.0, 1e16]).decode())
print(dumps({"numbers": [1, 2]}), dumps({"a": 1, "b": 2}), dumps({"rows": {"x": [1.5]}}))

for value in ("a\0b", "a\x0bb", 2**63, -(2**63)):
    show(lambda: dumps(value))
show(lambda: dumps(2**64))
show(lambda: dumps(-(2**63) - 1))
show(lambda: dumps(None))
show(lambda: dumps({"a": None}))
show(lambda: dumps({"a": [None]}))
show(lambda: dumps(UID(5)))
show(lambda: dumps({"u": UID(5)}))
show(lambda: dumps(datetime(1, 1, 1)))

there = timezone(timedelta(hours=2))
when = datetime(2020, 1, 2, 3, 4, 5, tzinfo=there)
show(lambda: dumps(when))
show(lambda: dumps(when, aware_datetime=True))
show(lambda: loads(dumps(when, aware_datetime=True), aware_datetime=True))
show(lambda: loads(dumps(when)))

pieces = [
    b"<dict><key></key><true/></dict>", b"<dict><key></key><key>b</key><true/></dict>", b"<dict><key/></dict>",
    b"<dict><key>a</key><array/></dict>", b"<dict><key>a</key></dict>", b"<array><key>a</key></array>",
    b"<array><string>a<b/>c</string>d<string/></array>", b"<dict>\n\n<true/></dict>", b"<date>2020Z</date>",
    b"<date>2020-01Z</date>", b"<date>2020-01-02Z</date>", b"<date>2020-01-02T05Z</date>",
    b"<date>2020-13-02T05Z</date>", b"<date>2020-01-02T05:06:07Zxx</date>", b"<date> 2020-01-02T05:06:07Z</date>",
    b"<date>2020-01-02T03:04:05Z</date>", b"<date>x</date>", b"<date>2020-01</date>",
    b"<data>QUJ</data>", b"<data>\n QU JD\n</data>", b"<data>!!</data>", b"<data>QUJD</data>",
    b"<integer>x</integer>", b"<integer>0x1F</integer>", b"<integer>0XFF</integer>", b"<integer> 5 </integer>",
    b"<integer>-0x1F</integer>", b"<integer>1_0</integer>", b"<integer></integer>", b"<integer>0x</integer>",
    b"<real>x</real>", b"<real>inf</real>", b"<real> 1e5 </real>", b"<true>x</true>",
    b"<dict><key>a</key><dict><key>b</key><array><dict/></array></dict></dict>",
    b"<string>a &amp; b\r\n c</string>", b"<array><foo><true/></foo></array>",
    b"<string><string>a</string></string>", b"<true/><false/>", b"<dict><true/></dict>",
    b"<dict><key>a</key><foo/></dict>", b"<string>a</string><string>b</string>", b"<foo/>", b"",
    b"<dict><key>a</key><integer>1</integer><key>a</key><integer>2</integer></dict>",
]
for piece in pieces:
    print(piece)
    show(lambda: loads(b"<plist>" + piece + b"</plist>"))

for data in [
    b"", b"x", b"<plist><string>a", b"<integer>5</integer>", b"  <plist><true/></plist>",
    b"<!DOCTYPE plist [<!ENTITY e 'x'>]><plist><string>&e;</string></plist>",
    b"<?xml version='1.0'?><!DOCTYPE plist [<!ENTITY e 'x'>]><plist><string>&e;</string></plist>",
    b"<?xml version='1.0'?><foo><true/></foo>", b"<plist><true/>", b"<?xml version='1.0' encoding='utf-16'?><plist/>",
    b"\xef\xbb\xbf<plist><true/></plist>", "<plist><true/></plist>".encode("utf-16"),
    b"<?xml version='1.0'?><!-- c --><plist><string>a<!-- c -->b</string></plist>",
]:
    print(data)
    show(lambda: loads(data))
show(lambda: loads("<plist><true/></plist>"))
show(lambda: loads(b"<plist><true/></plist>", fmt=FMT_BINARY))
show(lambda: loads(b"<foo/>", fmt=FMT_XML))

target = io.BytesIO()
plistlib.dump({"a": 1}, target)
plistlib.dump([1], target)
print(target.getvalue())
show(lambda: plistlib.load(io.BytesIO(b"<plist><true/></plist>")))

print(FMT_XML, repr(FMT_BINARY), FMT_XML.value, FMT_BINARY.value, list(plistlib.PlistFormat))
print(repr(UID(5)), UID(5) == UID(5), UID(7).__index__(), UID(5).data, hash(UID(3)) == hash(UID(3)))
print([1, 2, 3][UID(1)], hex(UID(255)))
show(lambda: UID(-1))
show(lambda: UID(2**64))
show(lambda: plistlib.InvalidFileException())
show(lambda: plistlib.InvalidFileException("other"))
print(issubclass(plistlib.InvalidFileException, ValueError))
