"""Tuples of any length that own objects and other tuples."""

from dataclasses import dataclass


class Animal:
    def __init__(self, name: str) -> None:
        self.name = name

    def __repr__(self) -> str:
        return f"<{self.name}>"


class Dog(Animal):
    pass


@dataclass
class Path:
    parts: tuple[str, ...]

    def child(self, name: str) -> "Path":
        return Path((*self.parts, name))

    def parent(self) -> "Path":
        return Path(self.parts[:-1])

    def __str__(self) -> str:
        return "/" + "/".join(self.parts)


def names(animals: tuple[Animal, ...]) -> list[str]:
    return [a.name for a in animals]


def paths(n: int) -> tuple[tuple[int, ...], ...]:
    if n == 0:
        return ((),)
    return tuple(p + (i,) for p in paths(n - 1) for i in range(2))


def collect(xs: list[int]) -> tuple[int, ...]:
    out: tuple[int, ...] = ()
    for x in xs:
        out += (x,)
        out += (x * 10, x * 100)
    return out


def key_of(*parts: int) -> tuple[int, ...]:
    return parts


cache: dict[tuple[str, tuple[int, ...]], int] = {}


def cached(name: str, *args: int) -> int:
    key = (name, args)
    if key in cache:
        print("hit", key)
        return cache[key]
    cache[key] = sum(args)
    return cache[key]


dogs: tuple[Dog, ...] = (Dog("a"), Dog("b"))
print(names(dogs), names((Dog("c"), Animal("d"))), dogs)
p = Path(("usr",)).child("lib").child("x")
print(p, p.parent(), p.parts, p)
print(paths(3), len(paths(5)))
print(collect([1, 2, 3]), collect([]))
print(cached("a", 1, 2), cached("a", 1, 2), cached("a", 1), cached("b", 1, 2), cached("a"), cached("a"))
print(sorted([(3,), (1, 2), (1,), (), (1, 1, 1)]), max([(1,), (1, 0)]), min([(1, 5), (1, 3)]))
print([1, 2] < [1, 3], [1, 2] < [1], [[2], [1, 5]] == [[2], [1, 5]], sorted([[2, 1], [1, 9], [1]]), max([[1], [2]]))
t = (1, 2)
row: tuple[int, ...] = t
print(row == t, t == row, row < (1, 3), (0,) < row, t + row, row + t, t in [row])
grid: tuple[tuple[float, float], ...] = ((1.0, 2.0), (3.0, 4.0))
for x, y in grid:
    print(x, y, x + y)
print(sum(x * y for x, y in grid), dict(grid))


class Bag:
    limit: tuple[int, ...] = (1, 2, 3)

    def __init__(self) -> None:
        self.items: tuple[str, ...] = ()

    def add(self, *names: str) -> None:
        self.items += names
        self.items = tuple(sorted(set(self.items)))


b = Bag()
b.add("z", "b")
b.add("a")
print(b.items, Bag.limit, b.limit[0])
a = [("x",), ("y", "z"), ()]
a[0] += ("w",)
print(a, a.index(("y", "z")), a.count(()), ("y", "z") in a, () in a)
m: dict[str, tuple[int, ...]] = {"a": ()}
m["a"] += (1,)
m["b"] = m.get("b", ()) + (5, 6)
m.setdefault("c", (7,))
print(m, m["b"][0], {k: len(v) for k, v in m.items()})
o: tuple[str, ...] | None = None
print(o, o is None)
o = ("q",)
print(o, len(o), "q" in o)
first, *rest = ("a", "b", "c")
print(first, rest, *row, sep="|")
print("%s and %s" % ("a", "b"), "{}".format(row), f"{row!r:>12}|", str(tuple([1.5])))
