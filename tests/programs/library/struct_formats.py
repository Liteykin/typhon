"""Every kind of value that `struct` knows, in all orders, with what Python says when it fails."""

import struct
import sys
from struct import Struct, calcsize, iter_unpack, pack, unpack, unpack_from

one = len(sys.argv)
zero = one - 1

# ---- Sizes and places ----

print([calcsize("bi"), calcsize("ib"), calcsize("b0i"), calcsize("bhilqdnN"), calcsize("x5s2p"), calcsize("c?")])
print([calcsize("<bhilqd"), calcsize(">2I"), calcsize("!4sH 2x"), calcsize("=bl"), calcsize("bl"), calcsize("")])

# ---- Whole numbers ----

print(pack("<bBhHiIlLqQ", -one, 255, -2, 65535, -3, 4294967295, -4, 4294967295, -5, 18446744073709551615).hex(" "))
print(pack(">bBhHiIlLqQ", -one, 255, -2, 65535, -3, 4294967295, -4, 4294967295, -5, 9223372036854775808).hex(" "))
print(pack("bhilqnBHILQN", one, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12).hex(" "))
print(unpack("bhilqnBHILQN", pack("bhilqnBHILQN", -one, -2, -3, -4, -5, -6, 7, 8, 9, 10, 11, 12)))
print(unpack("=bBhHiIlLqQ", bytes(range(60, 98))), unpack("!hHiIqQ", bytes(range(100, 128))))
print(pack(">H?", True, one), unpack(">3?", b"\0\1\5"), pack("???", "", "a", 0.0))


def range_of(number: int) -> None:
    try:
        print(pack("b", number), pack(">H", number), pack("<i", number), pack("Q", number), pack("q", number))
    except struct.error as problem:
        print(repr(problem), type(problem))


for number in (127, 128, -1, 70000 * one, 9223372036854775807 + zero):
    range_of(number)

# ---- Numbers with a point ----

for value in (one / 3, -0.0, 1e-7, 65519.99, 6e-8, float("inf"), float("nan"), 2.0**-24, 1e-40):
    print(pack("<efd", value, value, value).hex(" "), unpack(">e", pack(">e", value)), unpack("!f", pack("!f", value)))
for value in (65520.0, 3.4028235677973362e38, 3.4028235677973366e38, 1e300):
    try:
        print(pack(">f", value * one))
        print(pack(">e", value * one))
    except OverflowError as problem:
        print(problem)
print(pack(">fd", one, 2), unpack(">i", pack(">f", 1.5 * one))[0])

# ---- Texts ----

short, long = b"ab" * one, b"abcdefg" * one
print(pack("3s5sx2s0s", short, long, bytearray(long), long), pack("3p5p1p0p", short, long, long, long))
print(unpack("3s5sx2s0s", bytes(range(65, 76))), unpack("5p1p0p2c", b"\x09abcd\5xy"), unpack("5p", b"\2abcd"))
print(pack("cc", short[:one], b"z"))
try:
    pack("c", short)
except struct.error as problem:
    print(problem)

# ---- Many values ----

words = [number * number for number in range(16 * one)]
block = pack(">16L", *words)
print(block.hex(), list(unpack(">16L", block)) == words, sum(unpack(">16L", block)))
print(
    unpack("<300h", pack("<300h", *range(300 * one))) == tuple(range(300)), pack("100?", *words, *[one] * 84).count(1)
)
for count in (one, 3):
    try:
        print(pack("2h", *words[:count]))
    except struct.error as problem:
        print(problem)
print(sum(unpack("70d", bytes(560))), calcsize("100000x"))

# ---- Parts of something larger ----

data = bytes(range(20))
for low, high in iter_unpack("<Hh", data):
    print(low, high, end=" ")
print(list(iter_unpack(">I", data[:zero])), next(iter_unpack("4s", data)))
for offset in (0, 16, 17, -4, -3, -21, 99):
    try:
        print(unpack_from(">I", data, offset * one), unpack_from(">I", buffer=bytearray(data), offset=offset))
    except struct.error as problem:
        print(problem)
try:
    print(unpack("<I", data[:3 * one]))
except struct.error as problem:
    print(problem)
try:
    print(list(iter_unpack("<I", data[:7 * one])))
except struct.error as problem:
    print(problem)
try:
    print(list(iter_unpack("0i", data)))
except struct.error as problem:
    print(problem)

# ---- Into something ----

room = bytearray(b"\xff" * 12 * one)
struct.pack_into("<bxH", room, 2, 5, 700)
struct.pack_into(">I", room, -4 * one, 1)
print(room)
for offset in (9, -3, -13):
    try:
        struct.pack_into(">I", room, offset * one, 1)
    except struct.error as problem:
        print(problem)
try:
    struct.pack_into("<2h", room, zero, 1, 70000 * one)
except struct.error as problem:
    print(problem, room)

# ---- Formats with a name ----

ENTRY = Struct(">QHHI")
PAIR = f"<{2}h"


class Book:
    """Positions with their moves, one after the other."""

    def __init__(self) -> None:
        self.data = bytearray()
        self.head = Struct("4sB")

    def add(self, key: int, move: int, weight: int) -> None:
        self.data += ENTRY.pack(key, move, weight, 0)

    def entry(self, place: int) -> tuple[int, int, int, int]:
        return ENTRY.unpack_from(self.data, place * ENTRY.size)


def about(kind: struct.Struct) -> str:
    return f"{kind} {kind.size} {kind.format}"


book = Book()
for number in range(3 * one):
    book.add(number << 40, number, 7)
print(book.entry(2), [move for _, move, _, _ in ENTRY.iter_unpack(book.data)], book.head.pack(b"BOOK", one))
print(about(ENTRY), about(book.head), isinstance(ENTRY, Struct))
ENTRY.pack_into(book.data, 0, 1, 2, 3, 4)
print(ENTRY.unpack(book.data[:16]), unpack(PAIR, pack(PAIR, one, 2)))
try:
    ENTRY.unpack(b"")
except struct.error as problem:
    print(problem)
for data in (b"\x01", b"\x01\x02"):
    try:
        print(struct.unpack("<H", data))
    except (ValueError, struct.error) as error:
        print(type(error).__name__, error)
