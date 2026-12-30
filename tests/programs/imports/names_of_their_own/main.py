"""Files that have something of their own with a name that Python has too."""

import one
import two
from one import type as kind

id = 3
print(one.show(), "|", two.show(), id, kind)
one.change()
print(one.format, two.format, one.input, two.input, one.hash, two.hash, two.id)
print(format(3, "03d"), abs(-3))

import three
from math import sqrt as round
from own import max as biggest, Total, TimeoutError, size, sized
import own

hash = 50


def max(a: int, b: int) -> int:
    return a * 1000 + b


def len(xs: list[int]) -> int:
    return -7


print(three.bump(), hash, three.hash)
print(three.total([1, 2]), max(1, 2), len([1]))


class P:
    id: int = 4
    format: str = "x"

    def hash(self, input: int, sum: int = 3) -> int:
        return input + sum + self.id


print(biggest(1, 2), max(1, 2), round(4.0), Total().sum, size(size=4), P().hash(input=1), sized(size=5, max=2))
try:
    raise TimeoutError("own")
except TimeoutError as error:
    print(repr(error))
try:
    own.late()
except Exception as error:
    print(repr(error), isinstance(error, own.TimeoutError))


def zero() -> int:
    global sum
    sum = 5
    return sum


sum = 1
print(zero(), sum, own.adds([1, 2]))
