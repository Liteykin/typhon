"""`BufferedReader`, `BufferedWriter` and `BufferedRWPair` over files that a program writes itself."""

from collections.abc import Callable
import io, os, sys


def t(f: Callable[[], object]) -> None:
    try:
        r = f()
        print("ok", r)
    except Exception as e:
        print(type(e).__name__, e)


class Letters(io.RawIOBase):
    def __init__(self, parts: list[bytes]) -> None:
        self.parts = parts
        self.sizes: list[int] = []

    def readable(self) -> bool:
        return True

    def readinto(self, buffer: bytearray) -> int:
        self.sizes.append(len(buffer))
        if not self.parts:
            return 0
        part = self.parts.pop(0)
        buffer[:len(part)] = part
        return len(part)


class Sink(io.RawIOBase):
    def __init__(self) -> None:
        self.got: list[bytes] = []

    def writable(self) -> bool:
        return True

    def write(self, data: bytes) -> int:
        self.got.append(bytes(data))
        return len(data)


raw = Letters([b"one\ntw", b"o\nthree", b"\nfour\n", b"end"])
b = io.BufferedReader(raw, 16)
print(b.readline(), b.read(3), b.peek(), b.read1(2), b.read())
print(raw.sizes)
print(b, b.closed, b.readable(), b.seekable())
with io.BufferedReader(Letters([b"a\nb", b"\nc"])) as b2:
    for line in b2:
        print(line)
print(b2.closed)
t(lambda: b2.read())
print(Letters([b"ab", b"c"]).read(5), Letters([b"ab", b"c"]).readall())
s = Sink()
w = io.BufferedWriter(s, 4)
print(w.write(b"abc"), s.got, w.write(b"de"), s.got, w.write(b"0123456789"), s.got)
w.flush()
print(s.got)
w.write(b"zz")
w.close()
print(s.got, s.closed, w.closed)
t(lambda: w.write(b"a"))
b3 = io.BytesIO()
w = io.BufferedWriter(b3)
w.write(b"late")
print(b3.getvalue(), w.tell())
w.flush()
print(b3.getvalue())
r = w.detach()
t(lambda: w.write(b"x"))
print(r is b3, b3.closed)
p = io.BufferedRWPair(io.BytesIO(b"in\nput"), s2 := Sink())
print(p.readline(), p.read(2), p.write(b"out"), s2.got, p.flush(), s2.got, p.readable(), p.writable())
p.close()
print(p.closed)
t(lambda: io.BufferedReader(Sink()))
t(lambda: io.BufferedWriter(Letters([])))
t(lambda: io.BufferedReader(Letters([]), 0))
t(lambda: io.RawIOBase().read(3))
