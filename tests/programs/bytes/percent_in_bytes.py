"""Bytes that are formatted with `%`."""

import sys
from typing import Any

n = len(sys.argv)


def show(template: bytes, values: Any) -> None:
    try:
        print(template % values)
    except (TypeError, ValueError, OverflowError, KeyError) as e:
        print(type(e).__name__, e)


class A:
    def __bytes__(self) -> bytes:
        return b"<a>"

    def __repr__(self) -> str:
        return "Aé"


print(b"%c%c" % (65, b"b"), b"%.3d" % n, b"%s|%b" % (b"xy", bytearray(b"z")), b"%5s|%-5b|" % (b"xy", b"z"))
print(b"%a %r" % ("é", "é"), b"%x %o %e" % (255, 8, 1.5), b"\xff%d%%" % 3, b"%(a)s" % {b"a": b"1"})
print(b"%s" % A(), b"%r" % A(), b"%.1s" % b"abc", b"%*d" % (4, 7))
show(b"%s", "x")
show(b"%s", 3)
show(b"%c", 256)
show(b"%c", -1)
show(b"%c", b"ab")
show(b"%c", bytearray(b"q"))
show(b"%c", "x")
show(b"%d", "x")
show(b"%d", b"x")
show(b"%d %d", (1,))
show(b"%d", (1, 2))
show(b"%y", 1)
show(b"%", 1)
show(b"%(a)s", 1)
show(b"%(a)s", {"a": b"1"})
show(b"%f", None)
show(b"%s %d", (b"x", 2.7))
show(b"abc", ())
show(b"abc", 1)
show(b"\xe9%\xe9", 1)
show(b"%x", 1.5)
b = bytearray(b"%d-%s")
print(b % (1, b"x"), type(b % (1, b"x")).__name__)
