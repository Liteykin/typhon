"""The format says which types the values have."""

import struct

HEAD = struct.Struct("<4sH")


def parts(data: bytes) -> int:
    first, second, third = struct.unpack(">2I", data)
    return first + second + third


print(struct.pack(">I", "a"))
print(struct.pack(">3s", "abc"))
print(struct.unpack(">I", "abcd"))
struct.pack_into(">I", b"abcd", 0, 5)
print(HEAD.pack(b"ab", 2, 3))
name: str = HEAD.unpack(b"abcdef")[0]
number: int = struct.unpack("d", bytes(8))[0]
for row in struct.iter_unpack("<hh", bytes(8)):
    print(row[2])


def size_and_first(kind: struct.Struct, data: bytes) -> int:
    return kind.size + kind.unpack(data)[0]


print(size_and_first(HEAD, b"abcdef"), size_and_first(struct.Struct(">I"), b"abcd"))
