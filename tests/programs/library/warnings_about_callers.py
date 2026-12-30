"""Warnings about the caller: `stacklevel=2` and `@deprecated`."""

import functools
import linecache
import warnings
from collections.abc import Callable
from typing import Protocol
from warnings import deprecated, warn
def show(
    message: Warning | str, category: type[Warning], filename: str, lineno: int, file: object = None,
    line: str | None = None,
) -> None:
    print(category.__name__, message, linecache.getline(filename, lineno).strip(), sep=" | ")
warnings.showwarning = show
warnings.simplefilter("always")
def old(x: int) -> int:
    warnings.warn("old is old", DeprecationWarning, stacklevel=2)
    return x + 1
def other(x: int = 3, *rest: int, **more: int) -> int:
    """Doc."""
    warn("other is old", DeprecationWarning, 2)
    return x + len(rest) + len(more)
class A:
    def __init__(self, n: int) -> None:
        warnings.warn("A is old", FutureWarning, stacklevel=2)
        self.n = n
    def m(self, k: int) -> int:
        if k > 1:
            warn("m is old", stacklevel=2)
        return k
    @classmethod
    def c(cls) -> int:
        warn("c is old", stacklevel=2)
        return 1
    @staticmethod
    def s() -> int:
        warn("s is old", stacklevel=2)
        return 1
class B(A):
    def __init__(self) -> None:
        super().__init__(
            4)
    def m(self, k: int) -> int:
        return super().m(k) + 1 if k else warn("b", stacklevel=2) or 0
print(old(1))
print(other(), other(1, 2, 3),
      other(1, a=3))
a = A(3)
b = B()
print(a.m(2), b.m(2), a.c(), A.s())
f: Callable[[int], int] = old
print(f(4))
def apply(g: Callable[[int], int], x: int) -> int:
    return g(x)
print(apply(old, 5), apply(a.m, 5), apply(lambda x: old(x), 7))
def outer(n: int) -> int:
    def inner(k: int) -> int:
        warn("inner is old", stacklevel=2)
        return k + n
    return inner(1) + inner(2)
print(outer(3))
@deprecated("use new")
def dep(x: int) -> int:
    return x
@warnings.deprecated("use newer", category=FutureWarning)
def dep2() -> None:
    print("dep2")
@deprecated("quiet", category=None)
def dep3() -> None:
    print("dep3")
class D:
    @deprecated("no m")
    def m(self) -> int:
        return 5
    @classmethod
    @deprecated("no c", stacklevel=1)
    def c(cls) -> int:
        return 6
    @deprecated("no D")
    def __init__(self) -> None:
        pass
for i in range(2):
    dep(i)
dep2()
dep3()
print(D().m(), D.c())
def deco(f: Callable[[int], int]) -> Callable[[int], int]:
    @functools.wraps(f)
    def wrapper(x: int) -> int:
        return f(x)
    return wrapper
@deco
def decorated(x: int) -> int:
    warn("decorated is old", stacklevel=2)
    return x
decorated(3)
print([old(i) for i in range(2)])
def in_list(n: int) -> list[int]:
    return [warn(f"n {i}", stacklevel=2) or i for i in range(n)]
print(in_list(2))
def many(x: int, y: int = 2) -> int:
    warnings.warn(f"many {x}", stacklevel=2)
    return x + y
table: dict[str, Callable[[int], int]] = {"many": many}
print(table["many"](3))
print(list(map(many, [4, 5])), max([4, 5], key=many), sorted([1, 2], key=many))
print(many(*[7, 8]), many(**{"x": 7, "y": 8}))
class HasRun(Protocol):
    def run(self, x: int) -> int: ...
class Runs:
    def run(self, x: int) -> int:
        warnings.warn("run", stacklevel=2)
        return x
class Plain:
    def run(self, x: int) -> int:
        return x + 1
def go(thing: HasRun) -> int:
    return thing.run(3)
print(go(Runs()), go(Plain()))
def many_ways(x: int, *more: int, k: int = 1, **rest: int) -> int:
    warnings.warn("many ways", stacklevel=2)
    return x + sum(more) + k + sum(rest.values())
print(many_ways(1), many_ways(1, 2, 3), many_ways(1, k=4), many_ways(1, z=5), many_ways(*[1, 2], **{"q": 3}))
def warned(f: Callable[[int], int]) -> Callable[[int], int]:
    @functools.wraps(f)
    def inner(x: int) -> int:
        warnings.warn("inner", stacklevel=2)
        return f(x)
    return inner
@warned
def negated(x: int) -> int:
    return -x
print(negated(3))
def rec(n: int) -> int:
    warnings.warn(f"rec {n}", stacklevel=2)
    if n:
        return rec(n - 1)
    return 0
rec(2)
