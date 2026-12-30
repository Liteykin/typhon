"""Values of built-in types that lack what a protocol wants."""

from typing import Protocol, runtime_checkable


class HasLen(Protocol):
    def __len__(self) -> int: ...


class HasAbs[T](Protocol):
    def __abs__(self) -> T: ...


def size(x: HasLen) -> int:
    return len(x)


def more(x: HasAbs[int]) -> int:
    return abs(x)


print(size(3), more(2.5), size(None), more("a"))


@runtime_checkable
class Hashed(Protocol):
    def __hash__(self) -> int: ...


def test(x: int | None) -> bool:
    return isinstance(x, Hashed)
