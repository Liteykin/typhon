"""Code in a text doesn't see the names around it by itself."""

import sys
from timeit import repeat, timeit


def f(x: int) -> int:
    return x


def local(n: int) -> None:
    size = n
    print(timeit("f(size)", globals=globals()))


print(timeit("f(1)"))
print(timeit("f(1)", "x = 1"))
print(timeit("f('a')", setup="from __main__ import f"))
print(timeit("x = y", "y = 1; z: int = 'a'"))
print(timeit("sys.exit()"))
print(timeit(5))
print(timeit("f(1)", number="1", globals=globals()))
print(repeat("math.sqrt(2)", "import math", 3, 100))
local(3)
