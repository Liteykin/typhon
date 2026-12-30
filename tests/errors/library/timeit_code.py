"""What `timeit` can't measure, because no compiler could know the code or because it is none."""

import sys
from timeit import repeat, timeit


def f(x: int) -> int:
    return x


def local(n: int) -> None:
    print(timeit(f"f({n})", globals=globals()))
    print(timeit("f(1)", globals=locals()))


print(timeit("f(1", globals=globals()))
print(timeit("return 1"))
print(timeit("  x = 1"))
print(timeit("if f(1):\n    break", globals=globals()))
print(timeit("print(__name__)"))
print(timeit("from math import *; sqrt(2)"))
for name in ["f", "g"]:
    print(timeit(name + "(1)", globals=globals()))
code = "f(1)"
if len(sys.argv) > 4:
    code = "f(2)"
print(repeat(code, globals=globals()))
print(timeit(lambda: f(1), code))
local(3)
