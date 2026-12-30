"""`Iterable`, `Sequence` and `Collection` as parameters, for everything that fits them."""

from collections.abc import Collection, Iterable, Mapping, Sequence
from dataclasses import dataclass


@dataclass
class Animal:
    name: str

    def noise(self) -> str:
        return "..."


@dataclass
class Dog(Animal):
    def noise(self) -> str:
        return "woof"


def total(xs: Iterable[int]) -> int:
    result = 0
    for x in xs:
        result += x
    return result


def mean(xs: Sequence[float]) -> float:
    if not xs:
        return 0.0
    return sum(xs) / len(xs)


def middle(xs: Sequence[int]) -> int:
    return xs[len(xs) // 2]


def ends(xs: Sequence[str]) -> tuple[str, str]:
    return xs[0], xs[-1]


def tail(xs: Sequence[int]) -> int:
    count = 0
    for x in xs[1:]:
        count += x
    return count + total(xs[::2])


def show(scores: Mapping[str, int]) -> None:
    for name, score in scores.items():
        print(name, score, scores.get(name, 0), name in scores)
    print(len(scores), sum(scores.values()))


def noises(animals: Iterable[Animal]) -> str:
    return ", ".join(a.noise() for a in animals)


def words(parts: Iterable[str]) -> str:
    return "-".join(parts)


def unique(names: Collection[str]) -> list[str]:
    if "a" in names:
        print("has a", len(names))
    names = sorted(names)
    names.append("end")
    return names


def maybe(xs: Sequence[int] | None = None) -> int:
    if xs is None:
        return -1
    return len(xs)


def with_default(xs: Sequence[int] = (), more: Iterable[str] = ("x", "y")) -> int:
    n = len(xs)
    for m in more:
        n += len(m)
    return n


class Store:
    def __init__(self, items: Iterable[int]) -> None:
        self.items = list(items)

    def add(self, more: Iterable[int]) -> None:
        self.items.extend(more)
        self.items += more
        for m in more:
            self.items.append(m * 10)


def copied(xs: Iterable[int]) -> list[int]:
    seen = set(xs)
    out = [x + 1 for x in xs if x in seen]
    return out


def unpack(xs: Sequence[int]) -> int:
    a, b = xs
    return a * b


print(total([1, 2, 3]), total((4, 5)), total({7}), total(range(5)), total({3: "x", 4: "y"}), total(()), total([]))
print(mean([1.0, 2.5]), mean((1.0, 4.0)), mean(()))
print(middle(range(10)), middle((1, 2, 3)))
print(ends("hello"), ends(["a", "b"]), ends(("x", "y", "z")))
print(tail([1, 2, 3, 4]), tail(range(3)))
show({"a": 1, "b": 2})
print(noises([Dog("rex"), Dog("fido")]), noises([Animal("x"), Dog("y")]))
print(words("abc"), words({"k": 1}), words(["a", "b"]), words(("c", "d")))
print(unique({"b", "a"}), unique(("z", "q")), unique("hello"))
print(maybe(), maybe(None), maybe((1, 2)), maybe([1]), maybe(range(4)))
print(with_default(), with_default((1, 2)), with_default([1], more=["abc"]), with_default(more="hello"))
store = Store((1, 2))
store.add({3})
store.add(range(2))
store.add(store.items[:1])
print(store.items)
print(copied({5}), copied((1, 2)))
print(unpack((3, 4)), unpack([5, 6]))
d = {"k": 5}
print(total(d.values()), words(d.keys()))


def longest(xs: Sequence[str] | None = None, *, low: int = 0) -> int:
    best = low
    for x in xs or ():
        best = max(best, len(x))
    return best


def halves(xs: Sequence[float], ys: Sequence[float]) -> float:
    return sum(x * y for x, y in zip(xs, ys))


def both(xs: Sequence[int], flag: bool) -> list[int]:
    out: list[int] = []
    for i, x in enumerate(xs if flag else ()):
        out.append(i * x)
    return out + [total(xs), middle(xs)]


print(longest(), longest(("a", "bcd")), longest(low=4), longest("xy"))
print(halves((1.0, 2.0), [3.0, 4.0]))
print(both((3, 4, 5), True), both([3, 4, 5], False))


class Shape:
    def grow(self, by: Sequence[int]) -> int:
        return sum(by)


class Box(Shape):
    def grow(self, by: Iterable[int]) -> int:
        return 2 * sum(by)


def grown(shapes: Collection[Shape]) -> list[int]:
    return [s.grow((1, 2)) for s in shapes] + [s.grow(range(3)) for s in shapes]


print(grown((Shape(), Box())), grown([Box()]), Box().grow({4}))
