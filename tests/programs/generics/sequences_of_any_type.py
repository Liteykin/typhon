"""Generic functions and classes that take a `Sequence[T]`."""

from collections.abc import Callable, Iterable, Mapping, Sequence
from dataclasses import dataclass


def group[T, K](xs: Sequence[T], key: Callable[[T], K]) -> dict[K, list[T]]:
    out: dict[K, list[T]] = {}
    for x in xs:
        out.setdefault(key(x), []).append(x)
    return out


def last[T](xs: Sequence[T] | None) -> T | None:
    if xs is None or len(xs) == 0:
        return None
    return xs[-1]


def shown[T](xs: Sequence[T]) -> Sequence[T]:
    print(xs)
    return xs


def deep[T](rows: Sequence[Sequence[T]]) -> int:
    return sum(len(row) for row in rows)


@dataclass
class Stack[T]:
    items: Sequence[T]

    def top(self) -> T:
        return self.items[-1]


def halves(xs: Sequence[int]) -> tuple[Sequence[int], Sequence[int]]:
    middle = len(xs) // 2
    return xs[:middle], xs[middle:]


def merged(maps: Iterable[Mapping[str, Sequence[int]]]) -> dict[str, list[int]]:
    out: dict[str, list[int]] = {}
    for one in maps:
        for name, xs in one.items():
            out.setdefault(name, []).extend(xs)
    return out


def some_row(flag: bool) -> tuple[int, ...] | None:
    return (4, 5) if flag else None


print(group(["apple", "avocado", "banana"], lambda w: w[0]))
print(group((1, 2, 3), lambda n: n % 2 == 0))
print(last([1, 2]), last(("a", "b")), last(some_row(True)), last(some_row(False)))
print(shown((1, 2)), shown(("a",)))
print(deep([(1, 2), (3,)]))
print(Stack((1, 2)), Stack((1, 2)).top(), Stack(("x",)).top())
print(halves([1, 2, 3]))
print(merged([{"a": (1, 2)}, {"a": (3,), "b": ()}]))
