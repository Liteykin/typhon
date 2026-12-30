"""A buffer with another size than the format has."""

import struct
import sys


def head(data: bytes) -> tuple[bytes, int]:
    return struct.unpack("<4sI", data)


print(head(b"RIFF\1\0\0\0"))
print(head(b"RIFF" * len(sys.argv)))
