"""Names for types that another file uses, or takes from here."""

from __future__ import annotations

from collections.abc import Callable, Iterable, Sequence
from typing import Dict, List, Optional, TypeAlias, TypeVar, Union

import shapes
from shapes import Grid, Loader, Named

T = TypeVar("T")
K = TypeVar("K")

Number = int
Vector = list[float]
Matrix = List[Vector]
Handler = Callable[[str, Number], bool]
Maybe = Optional[T]
Table: TypeAlias = "dict[str, list[int]]"
Pairs = Dict[K, tuple[T, T]]
Numbers = Sequence[float]
MaybeInt = int | None

type Pair[A] = tuple[A, A]
type Both[A, B = str] = tuple[A, B]
type Tree = list[Pair[int]]


class Node:
    def __init__(self, value: Number, next: Link = None) -> None:
        self.value = value
        self.next: Link = next


Link = Union[Node, None]


def dot(a: Vector, b: Vector) -> float:
    return sum(x * y for x, y in zip(a, b))


def apply(handler: Handler, items: Iterable[Pair[str]]) -> list[bool]:
    return [handler(a, len(b)) for a, b in items]


def first(items: List[T]) -> Maybe[T]:
    return items[0] if items else None


def mean(xs: Numbers) -> float:
    return sum(xs) / len(xs)


def swap[X](pair: Pair[X]) -> Pair[X]:
    a, b = pair
    return b, a


m: Matrix = [[1.0, 2.0], [3.0, 4.0]]
print(dot(m[0], m[1]), mean([1.0, 2.5]), mean((1.0, 2.0)))
print(apply(lambda name, size: len(name) == size, [("ab", "cd"), ("a", "bcd")]))
print(first([3, 4]), first(["x"]), first(list[int]()) if False else None)
table: Table = {"a": [1, 2]}
pairs: Pairs[str, int] = {"p": (1, 2)}
print(table, pairs, swap((1, 2)), swap(("a", "b")))
both: Both[int] = (1, "one")
other: Both[int, float] = (1, 1.5)
print(both, other)
tree: Tree = [(1, 2)]
print(tree, Number("12") + 1)
chain = Node(1, Node(2))
at: Link = chain
while at is not None:
    print(at.value)
    at = at.next
grid: Grid = {(0, 1): Named("x")}
print(grid[0, 1].name, shapes.show(grid))
load: Loader[int] = lambda text: [len(text)]
print(load("abc"))
other_grid: shapes.Grid = {}
print(len(other_grid))
x: MaybeInt = None
print(x)
