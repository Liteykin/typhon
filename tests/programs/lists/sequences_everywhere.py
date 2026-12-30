"""`Sequence`, `Mapping` and `Collection` as results, fields, module variables and in each other."""

from collections.abc import Collection, Iterable, Iterator, Mapping, Sequence
from dataclasses import dataclass
from typing import NamedTuple


def total(rows: Sequence[Sequence[float]]) -> float:
    return sum(sum(row) for row in rows)


def names() -> Sequence[str]:
    return ["a", "b"]


def corners() -> Sequence[int]:
    return (1, 2, 3)


def table() -> Mapping[str, int]:
    return {"a": 1}


def groups(m: Mapping[str, Sequence[int]]) -> int:
    return sum(len(v) for v in m.values())


def flat(rows: Iterable[Iterable[int]]) -> list[int]:
    return [x for row in rows for x in row]


@dataclass
class Box:
    items: Sequence[int]
    more: Mapping[str, int]
    names: Sequence[str] = ()


LEVELS: Sequence[str] = ("low", "high")
WORDS: Sequence[str] = ["low", "high"]
ALLOWED: Collection[str] = {"only"}
EMPTY: Sequence[int] = ()


def maybe(xs: Sequence[int] | None = None) -> int:
    return 0 if xs is None else len(xs)


def dicts(rows: Iterable[Mapping[str, int]]) -> int:
    return sum(row["a"] for row in rows)


def pairs(ps: Iterable[tuple[str, Sequence[int]]]) -> None:
    for name, xs in ps:
        print(name, xs)


class Stats:
    def __init__(self, values: Sequence[float], names: Mapping[str, int]) -> None:
        self.values = values
        self.names = names

    def mean(self) -> float:
        return sum(self.values) / len(self.values)

    def __repr__(self) -> str:
        return f"Stats({self.values}, {self.names})"


class Fixed:
    def __init__(self, sides: Sequence[int], label: str = "") -> None:
        self.sides: Sequence[int] = sides
        self.label = label


def tail(xs: Sequence[int]) -> Sequence[int]:
    return xs[1:]


def show(xs: Sequence[int]) -> None:
    print("show", xs)
    show_again(xs)


def show_again(xs: Sequence[int]) -> None:
    print("again", xs, xs[0], len(xs))


def count(xs: Iterable[int]) -> int:
    n = 0
    for _ in xs:
        n += 1
    return n


def lines(text: str) -> Iterator[Sequence[str]]:
    for line in text.split(";"):
        yield line.split(",")


class Row(NamedTuple):
    name: str
    cells: Sequence[int]


def longest(rows: Sequence[Sequence[int]]) -> Sequence[int]:
    best = rows[0]
    for row in rows:
        if len(row) > len(best):
            best = row
    return best


print(total([[1.0], [2.0, 3.0]]), names(), corners(), table(), groups({"a": [1, 2]}), flat([[1], [2, 3]]))
print(Box([1], {}), LEVELS, WORDS, EMPTY, maybe(), maybe((1, 2)), dicts([{"a": 2}]))
print(Box([1], {"a": 1}, ("x", "y")).names)
pairs([("a", [1]), ("b", [])])
stats = Stats([1.0, 2.0], {"a": 1})
print(stats.mean(), stats)
print(tail([1, 2, 3]))
show((1, 2))
print(count([1]), count((1, 2)), count({1, 2, 3}), count(x for x in range(4)))
print("only" in ALLOWED, "x" in ALLOWED, len(ALLOWED))
for part in lines("a,b;c"):
    print(part)
print(Fixed((3, 4)).sides, Fixed((1, 2, 3), "t").sides)
print(Row("a", [1, 2]))
print(longest([(1, 2), (1, 2, 3), (4,)]))
levels: Sequence[int]
levels = (1, 2)
levels = levels + (3,)
print(levels)
