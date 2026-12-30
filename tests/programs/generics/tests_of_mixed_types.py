"""In a condition, both sides of `or` can have different types, also in generic code."""

import sys

n = len(sys.argv)


def tell[T](x: T, y: float) -> T:
    if (y or True) or (not n):
        print("always")
    if (y and x) or (y and not n):
        print("both")
    while (x or y) and (not n or ""):
        print("never")
    return x


print(tell(n > 0, 1.5), tell("s", 0.0), tell([n], 2.5), tell("", 0.5))
