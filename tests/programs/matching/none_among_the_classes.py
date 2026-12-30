"""`isinstance` with the class of `None` among others, for values that are computed right there."""

from collections.abc import Hashable
from types import NoneType
calls: list[int] = []


def f(n: int) -> int | str | None:
    calls.append(n)
    return None if n == 0 else n if n < 3 else "x"


print(isinstance([1], Hashable), isinstance((1,), Hashable), isinstance(None, Hashable))
print([isinstance(f(n), (int, NoneType)) for n in range(5)], isinstance(f(1) or None, int | None), calls)
if isinstance(f(4), (str, type(None))):
    print("yes")
print(any(isinstance(f(n), str | None) for n in (1, 2)), len(calls))
