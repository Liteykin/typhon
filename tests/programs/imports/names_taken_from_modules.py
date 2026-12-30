"""Variables, parameters and functions that take the name of a module or of something from it."""

from operator import add as plus
import json
import math
import operator
import os.path


def after(json: int) -> int:
    return json + 1


def inside() -> int:
    operator = 5
    os = 3
    return operator + os


def multiplied() -> int:
    def plus(a: int, b: int) -> int:
        return a * b

    return plus(3, 4)


print(after(1), inside(), multiplied())
print(plus(3, 4), json.dumps([1]), operator.add(1, 2), os.path.basename("a/b"), math.floor(2.5))
json = 3
print(json)
for plus in range(2):
    print(plus)


def math() -> int:
    return 5


print(math())
