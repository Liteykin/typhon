"""Generators as arguments of generic functions, with `with`, `try` and `return` on the way."""

from collections.abc import Callable, Iterable, Iterator
from dataclasses import dataclass


class Noisy:
    def __init__(self, name: str) -> None:
        self.name = name

    def __enter__(self) -> "Noisy":
        print("enter", self.name)
        return self

    def __exit__(self, *rest: object) -> None:
        print("exit", self.name)


@dataclass
class Point:
    x: int
    label: str = "p"


def group[K, V](items: Iterable[V], key: Callable[[V], K]) -> dict[K, list[V]]:
    found: dict[K, list[V]] = {}
    for item in items:
        found.setdefault(key(item), []).append(item)
    return found


def last[T](items: Iterable[T], default: T) -> T:
    result = default
    for item in items:
        result = item
    return result


def guarded(items: Iterable[str]) -> list[str]:
    result: list[str] = []
    with Noisy("guard") as guard:
        for item in items:
            if item == "stop":
                return result
            if item == "skip":
                continue
            result.append(guard.name + item)
        else:
            result.append("else")
    return result


def split(items: Iterable[int]) -> tuple[list[int], list[int]]:
    low: list[int] = []
    high: list[int] = []
    for item in items:
        (low if item < 10 else high).append(item)
    return low, high


class Store:
    def __init__(self) -> None:
        self.items: list[int] = []
        self.best: int | None = None

    def fill(self, items: Iterable[int]) -> "Store":
        self.items.extend(items)
        return self

    def take(self, items: Iterable[int]) -> int:
        for item in items:
            if self.best is None or item > self.best:
                self.best = item
            self.items.append(item)
        return len(self.items)

    def refill(self) -> int:
        return self.take(item + 1 for item in self.items if len(self.items) < 12)

    def __iter__(self) -> Iterator[int]:
        for item in self.items:
            yield item


words = ["apple", "bean", "avocado", "cherry", "beet"]
print(group((w for w in words if len(w) > 4), lambda w: w[0]))
print(group((Point(len(w), w) for w in words), key=lambda p: p.x))
print(last((w.upper() for w in words), "none"), last((w for w in words if w > "z"), "none"))
print(guarded(w for w in ["a", "skip", "b"]))
print(guarded(w for w in ["a", "stop", "b"]))
low, high = split(len(w) * 2 for w in words)
print(low, high)
store = Store().fill(n for n in range(3))
print(store.take(n * n for n in range(4)), store.best, store.items)
print(store.refill(), store.items)
print(Store().fill(store).fill(x for x in [7]).items)


def outer(limit: int) -> int:
    seen = 0

    def note(n: int) -> int:
        nonlocal seen
        seen += n
        return n

    best = last((note(n) for n in range(limit) if n % 2), 0)
    return best * 100 + seen


print(outer(8))
for n in range(3):
    if last((k for k in range(n)), -1) == 1:
        print("found", n)
        break
    print("not", n)
total = 0
while total < 20:
    total += last((total + k for k in range(3)), 0) + 1
print(total)


def chunk(items: Iterable[int], size: int) -> Iterator[list[int]]:
    part: list[int] = []
    for item in items:
        part.append(item)
        if len(part) == size:
            yield part
            part = []
    if part:
        yield part


def running(items: Iterable[int]) -> Iterator[int]:
    total = 0
    for item in items:
        total += item
        yield total


for part in chunk(running(n for n in range(7)), 3):
    print(part)
print([sum(part) for part in chunk((n * n for n in range(5)), 2)])
print(list(running(chunk_sum for chunk_sum in map(sum, chunk(range(9), 4)))))
try:
    print(last((10 // (2 - n) for n in range(5)), 0))
except ZeroDivisionError as error:
    print("caught", error)


print(list(running(n for n in (m * 2 for m in [1, 2, 3]))))
