"""An item that an object below `bytearray` doesn't have."""

import sys


class Buffer(bytearray):
    def item(self, place: int) -> int:
        return self[place]


class Pair(tuple[int, ...]):
    pass


try:
    print(Pair([1, 2])[len(sys.argv) + 5])
except IndexError as error:
    print(error)
buffer = Buffer(b"abc")
buffer[0] = 65
print(buffer)
print(buffer.item(len(sys.argv) + 5))
