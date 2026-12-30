"""Numbers, modes of files, encodings and patterns in texts that only the running program knows."""

import os
import re
import tempfile
from collections.abc import Callable


def said(*asks: Callable[[], object]) -> None:
    for ask in asks:
        try:
            print(repr(ask()), end=" ")
        except FileExistsError as error:
            print(error.strerror, end=" ")
        except (ValueError, OverflowError, LookupError, re.error) as error:
            print(type(error).__name__, error, end=" ")
    print()


for text in ("0x_1F", "0X1f", "0b101", "0B2", "0o17", "0O8", "012", "00", "0_0", "0x", "_1", "1__2", "1_", "-0x1", "+5", " 7 ", "", "z", "1 2"):
    said(lambda: int(text), lambda: int(text, 0), lambda: int(text, 16), lambda: int(text, 2), lambda: int(text, 36))
for text in ("1_0.5", "1__0", "_1", "1_", "1._5", "1e1_0", "1_e5", "nan", "-inf", "infinity", "0x1", "", " 2.5\n", "1e400", "1d5"):
    said(lambda: float(text))
with tempfile.TemporaryDirectory() as folder:
    file = os.path.join(folder, "file")
    for mode in ("w", "a+", "x", "r", "rt", "q", "rr", "rw", "bt", "+", "", "t", "r+t", "wbt", "ä"):
        said(lambda: open(file, mode).mode)
    for encoding in ("utf-8", "UTF 8", "u8", "UTF_8_SIG", "utf-8-sig", "utf"):
        def through() -> object:
            with open(file, "w", encoding=encoding) as made:
                made.write("ä")
            with open(file, "rb") as raw:
                return raw.read()
        said(through)
for count in ("4294967294", "4294967295", "99999999999999999999"):
    said(lambda: re.compile("a{" + count + "}").pattern, lambda: re.compile("a{," + count + "}").pattern)
    said(lambda: re.fullmatch("a{1," + count + "}", "aaa"))
for pattern in ("a{3,2}", "a{2,3}{4}", "x{,}", "x{,y", "x{2", "x{a}"):
    said(lambda: re.compile(pattern).fullmatch("xx"))
