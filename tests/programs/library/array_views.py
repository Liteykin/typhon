"""Views of arrays, and arrays where functions want bytes."""

import copy
import io
import struct
import sys
import zlib
from array import ArrayType, array
from typing import Callable, Protocol


class Countable(Protocol):
    def __len__(self) -> int: ...


def size(items: Countable) -> int:
    return len(items)


numbers = array("h", [1, 2, 3, -4])
view = memoryview(numbers)
print(view[1], view[-1], view.format, view.itemsize, len(view), view.nbytes, view.readonly, view.tolist())
view[1] = 7
view[2:] = memoryview(array("h", [8, 9]))
print(numbers, isinstance(numbers, ArrayType), size(numbers))
changes: list[Callable[[], object]] = [
    lambda: numbers.append(1),
    lambda: numbers.pop(),
    lambda: numbers.extend([1]),
    lambda: numbers.insert(0, 1),
    lambda: numbers.remove(1),
    lambda: numbers.clear(),
    lambda: numbers.frombytes(b"ab"),
    lambda: numbers.fromlist([1]),
    lambda: numbers.fromlist([]),
    lambda: numbers.frombytes(b""),
    lambda: numbers.byteswap(),
    lambda: numbers.reverse(),
]
for change in changes:
    try:
        print(change())
    except BufferError as error:
        print(error)
try:
    del numbers[:1]
except BufferError as error:
    print(error)
try:
    numbers[:1] = array("h", [1, 2])
except BufferError as error:
    print(error)
numbers[:1] = array("h", [5])
view.release()
numbers.append(len(sys.argv))
print(numbers)

for some in (array("b", [1, 2]), array("H", [1, 2]), array("i", [1, 2]), array("L", [1, 2]), array("q", [1, 2])):
    with memoryview(some) as part:
        part[0] = 100
        print(part.format, part.itemsize, part[0], bytes(part), some)

halves = array("d", [0.5, 1.5])
print(bytes(halves), bytearray(numbers), bytes(array("w", "aé")))
print(zlib.crc32(halves), struct.unpack("<hh", numbers[:2]), array("b", bytes(numbers)))
file = io.BytesIO()
print(file.write(numbers), file.write(memoryview(b"abc")[1:]), file.getvalue())

twin = copy.copy(numbers)
twin.append(1)
print(len(numbers), len(twin), copy.deepcopy(numbers) == numbers)
