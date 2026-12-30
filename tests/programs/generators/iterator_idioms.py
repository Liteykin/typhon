"""Idioms with iterators: rows out of one iterator, a first item apart from the others, and windows."""

from collections.abc import Iterable, Iterator
from itertools import islice, tee, zip_longest


def triples(xs: list[int]) -> list[tuple[int, ...]]:
    return list(zip(*[iter(xs)] * 3))


def grouper(iterable: Iterable[str], n: int, fill: str) -> Iterator[tuple[str, ...]]:
    return zip_longest(*[iter(iterable)] * n, fillvalue=fill)


def chunks(xs: Iterable[int], n: int) -> Iterator[tuple[int, ...]]:
    it = iter(xs)
    while chunk := tuple(islice(it, n)):
        yield chunk


def steps(xs: Iterable[int]) -> list[tuple[int, int]]:
    it = iter(xs)
    last = next(it, None)
    out: list[tuple[int, int]] = []
    if last is None:
        return out
    for x in it:
        out.append((last, x))
        last = x
    return out


def windows[T](xs: Iterable[T], n: int) -> Iterator[tuple[T, ...]]:
    window: list[T] = []
    for x in iter(xs):
        window.append(x)
        if len(window) == n:
            yield tuple(window)
            window.pop(0)


def split[T](xs: Iterable[T]) -> tuple[list[T], list[T]]:
    it = iter(xs)
    return [next(it)], list(it)


def first(xs: Iterable[int], default: int = -1) -> int:
    return next(iter(xs), default)


class Reader:
    def __init__(self, lines: Iterable[str]) -> None:
        self.lines = iter(lines)
        self.count = 0

    def next(self) -> str | None:
        for line in self.lines:
            self.count += 1
            return line.strip()
        return None


class Bag:
    def __iter__(self) -> Iterator[str]:
        yield "a"
        yield "b"


print(triples([1, 2, 3, 4, 5, 6, 7]))
print(list(grouper("abcde", 2, "-")), list(grouper(["x", "y", "z"], 2, "?")))
print(list(chunks([1, 2, 3, 4, 5], 2)), list(chunks(range(4), 3)), list(chunks({1: 2}, 3)))
print(steps([1, 2, 3]), steps(()), steps({4, 5}), steps(range(3)), steps(map(len, ["a", "bb"])))
print(steps(filter(None, [0, 1, 2])), steps(x * x for x in (3, 4)))
print(list(windows("hello", 3)), list(windows(range(4), 2)), list(windows({"a": 1, "b": 2}, 2)))
print(list(windows(zip("ab", [1, 2]), 1)), list(windows(Bag(), 2)))
print(split([1, 2]), split({1: 2, 3: 4}.items()), split({1: 2, 3: 4}.keys()), split({1: "a", 3: "b"}.values()))
print(split(Bag()), split(range(3)), split("xyz"), split(enumerate("ab")))
print(first([]), first([5]), first({7: 1}), first({8}), first(range(2, 4)), first(x for x in range(9, 10)))
for reader in (Reader(["x ", " y"]), Reader(line for line in ("p", "q ")), Reader(open(__file__))):
    print(reader.next(), reader.next(), reader.count)
print(list(zip(*tee([1, 2, 3]))))
a, b = tee(x for x in range(4))
next(b)
print(list(zip(a, b)))
print(list(zip(*[iter("abcdef")] * 2)), list(zip(*[{1, 1}, {2}])), list(zip(*[Bag(), Bag()])))
