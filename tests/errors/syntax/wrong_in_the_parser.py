"""Mistakes that are found while the program is read."""

import struct
import timeit
from dataclasses import dataclass
from enum import Flag

count: "int int" = 5


@dataclass
class Point:
    x: int = 5
    y: int


def ordered(first: int = 1, second: int) -> None:
    pass


def outside() -> None:
    nonlocal count


class Side(Flag, boundary=5):
    LEFT = 1


print("%(name)s" % (5,))
print(dir(1, 2))
print(struct.pack("<\0", 1))
print(struct.pack("ä", 1))
print(struct.pack("F", 1))
print(timeit.timeit("x = = 5", number=1))


class Empty:
print("a class needs a body")
