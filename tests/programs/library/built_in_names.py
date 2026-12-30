"""The module with what Python has everywhere."""

import builtins
import builtins as b
import sys
from builtins import KeyError as Missing
from builtins import len as size
from builtins import sorted


def early(value: object) -> None:
    builtins.print("early", value)
    print("own", value)


def print(*values: object, end: str = "\n") -> None:
    builtins.print("->", *values, end=end)


def open(path: str) -> str:
    with builtins.open(path) as file:
        return file.readline()




def total(numbers: builtins.list[builtins.int]) -> builtins.int:
    return builtins.sum(numbers) + b.max(numbers)


sum = 3
n = len(sys.argv)
early(n)
print("own", n, end="!\n")
builtins.print(builtins.len([1, 2]), b.max(1, 5), builtins.str(n) + "x", sorted([2, 1]), size("abc"))
builtins.print(total([1, 2, n]), sum, isinstance(n, builtins.int), builtins.ValueError("a"))
builtins.print(open(__file__), end="")
try:
    raise builtins.KeyError("k")
except builtins.LookupError as error:
    builtins.print(repr(error))
try:
    raise Missing("m")
except KeyError as error:
    builtins.print(repr(error), builtins.type(error).__name__)
builtins.print([*builtins.map(builtins.abs, [-1, 2])], builtins.dict(a=1))
