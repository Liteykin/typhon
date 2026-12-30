"""Classes below `bytes` and `bytearray`."""

import copy
import sys
from typing import Any


class Digest(bytes):
    def text(self) -> str:
        return self.hex()

    @property
    def first(self) -> int:
        return self[0]


class Packet(bytes):
    def __repr__(self) -> str:
        return f"Packet({super().__repr__()})"

    def __len__(self) -> int:
        return super().__len__() + 100


class Buffer(bytearray):
    def push(self, *values: int) -> "Buffer":
        for value in values:
            self.append(value)
        return self

    def take(self, count: int) -> bytes:
        head = bytes(self[:count])
        del self[:count]
        return head


n = len(sys.argv)
d = Digest(b"ab\x00")
print(d, repr(d), str(d), f"{d!r}", d.text(), d.first, d[n], len(d), d[1:], d + b"c", b"x" + d, d * 2, type(d).__name__)
print(d == b"ab\x00", b"ab\x00" == d, d < b"b", d < Digest(b"b"), hash(d) == hash(b"ab\x00"), {d: 1}[d], d in {d})
print(list(d), [x for x in d], 97 in d, b"b" in d, d.startswith(b"a"), d.upper(), d.find(b"b"), d.split(b"b"), bool(d), bytes(d))
print(Digest(), Digest(3), Digest([1, 2]), Digest("hé", "utf-8"), Digest("a", encoding="ascii"), Digest(bytearray(b"q")), Digest(d))
print(isinstance(d, bytes), isinstance(d, Digest), d.decode("latin-1"), b"".join([d, d]), int.from_bytes(d, "big"))
k = Packet(b"xyz")
print(k, len(k), k[0], [k])
b = Buffer(b"ab")
print(b.push(99, 100), b.take(2), b, len(b), b == b"cd", b == bytearray(b"cd"), type(b).__name__, bool(b))
b += b"ef"
b.extend([n, 2])
b[0] = 65
b[1:3] = b"___"
print(b, bytes(b), b[0], b[1:], b + b"z", b.pop(), b, list(b), b.hex(), Buffer(), Buffer(2), Buffer("x", "ascii"), Buffer([7]))
b.clear()
print(b, b.copy(), copy.copy(d), type(copy.copy(d)) is Digest, copy.deepcopy(b), copy.copy(b))


def size(data: bytes) -> int:
    return len(data)


print(size(d), sorted([Digest(b"b"), Digest(b"a")]), max(d), d.count(b"a"), sum(d))
any: Any = d
print(any, len(any), any[0], type(any).__name__, any == b"ab\x00")
try:
    print(d[n + 9])
except IndexError as error:
    print(error)
try:
    b.push(300)
except ValueError as error:
    print(error, b)
