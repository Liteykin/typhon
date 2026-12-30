"""Formats that `struct` can't read, or that nobody knows before the program runs."""

import struct
from struct import Struct, calcsize

PAIR = ">2I"


def packed(order: str, value: int) -> bytes:
    return struct.pack(order + "I", value)


print(struct.pack(PAIR, 1), struct.pack(">H", 1, 2))
struct.pack_into(PAIR, bytearray(8), 0, 1, 2, 3)
print(struct.unpack("2 H", b"abcd"))
print(calcsize("H>"))
print(calcsize("<n"), calcsize("i3"))
print(Struct("99999999999999999999i"))
print(struct.pack("P", 1))
print(struct.unpack(">70I2H", bytes(284)))
print(struct.unpack(b">I", b"abcd"))
print(struct.pack(*[1, 2]))
