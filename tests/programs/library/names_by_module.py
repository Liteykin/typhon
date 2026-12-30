import types
import typing
from types import TracebackType

x: typing.Deque[int] = typing.Deque([1])
print(x)
y: typing.DefaultDict[str, int] = typing.DefaultDict(int)
y["a"] += 1
print(y)


def f(c: typing.Counter[str], d: typing.FrozenSet[int]) -> int:
    return c["a"] + len(d)


print(f(typing.Counter("abca"), frozenset([1])))
trace: TracebackType | None = None
print(trace)


def g(x: types.TracebackType | None) -> bool:
    return x is None


class A:
    def __enter__(self) -> int:
        return 1

    def __exit__(self, a: type[BaseException] | None, b: BaseException | None, c: TracebackType | None) -> bool:
        print(repr(b), c is None)
        return True


print(g(None))
with A() as a:
    print(a)
