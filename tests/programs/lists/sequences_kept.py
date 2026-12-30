"""`Sequence` as the type of fields and defaults, which keep a list or a tuple."""

from collections.abc import Collection, Iterable, Sequence
from dataclasses import dataclass, field


@dataclass
class A:
    names: Sequence[str] = ()


@dataclass
class B:
    names: Sequence[str] = field(default_factory=list)
    pair: Sequence[int] = (1, 2)


@dataclass(frozen=True)
class C:
    names: Sequence[str] | None = None


def show(xs: Sequence[int] = ()) -> None:
    print(xs)


def look(xs: Sequence[int] = ()) -> int:
    return len(xs)


def keep(xs: Sequence[int] = (1, 2)) -> Sequence[int]:
    return xs


def first(xs: Sequence[int] | None = None) -> Sequence[int]:
    if xs is None:
        return ()
    return xs


class Base:
    def __init__(self, parts: Iterable[str]) -> None:
        self.parts = list(parts)


class Child(Base):
    def __init__(self, parts: Sequence[str], more: Sequence[str]) -> None:
        super().__init__(parts)
        self.more = more
        self.count = len(parts)


def swap(pair: Sequence[int]) -> Sequence[int]:
    a, b = pair
    return b, a


def keys(d: dict[str, int]) -> Collection[str]:
    return set(d)


print(A(), B(), C(), C(("x",)))
show()
show((1, 2))
print(look(), look([1]), look((1, 2)))
print(keep(), keep((3,)))
print(first(), first((1,)))
child = Child(["a"], ("b", "c"))
print(child.parts, child.more, child.count)
print(Base({"x"}).parts, Base(c for c in "ab").parts)
print(swap((1, 2)))
print(keys({"a": 1}))
