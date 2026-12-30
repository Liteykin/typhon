"""Generic classes and functions with `TypeVar` and `Generic`: a linked list, a pair and sums."""

from __future__ import annotations

from collections.abc import Callable, Iterable, Sequence
from dataclasses import dataclass, field
from typing import Generic, TypeVar

T = TypeVar("T")
K = TypeVar("K")
V = TypeVar("V")
N = TypeVar("N", int, float)


@dataclass
class Node(Generic[T]):
    value: T
    next: Node[T] | None = None


class LinkedList(Generic[T]):
    def __init__(self) -> None:
        self.head: Node[T] | None = None
        self.size = 0

    def add(self, value: T) -> None:
        self.head = Node(value, self.head)
        self.size += 1

    def to_list(self) -> list[T]:
        result: list[T] = []
        node = self.head
        while node is not None:
            result.append(node.value)
            node = node.next
        return result


@dataclass
class Pair(Generic[K, V]):
    key: K
    value: V
    tags: list[K] = field(default_factory=list)


def total(xs: Iterable[N], start: N) -> N:
    result = start
    for x in xs:
        result += x
    return result


def apply_all(xs: list[T], f: Callable[[T], K]) -> list[K]:
    return [f(x) for x in xs]


def group(xs: Sequence[T], key: Callable[[T], K]) -> dict[K, list[T]]:
    result: dict[K, list[T]] = {}
    for x in xs:
        result.setdefault(key(x), []).append(x)
    return result


def pick(x: T | None, other: T) -> T:
    return other if x is None else x


numbers = LinkedList[int]()
for i in range(5):
    numbers.add(i * i)
print(numbers.to_list(), numbers.size)
words = LinkedList[str]()
words.add("one")
words.add("two")
print(words.to_list())
print(Pair("a", 1), Pair(2, 3.5))
p = Pair("k", [1, 2])
p.tags.append("new")
print(p, p.key.upper(), sum(p.value))
print(total([1, 2, 3], 0), total([1.5, 2.5], 0.0), total(range(10), 5))
print(apply_all([1, 2, 3], lambda x: str(x) + "!"))
print(apply_all(["a", "bb"], len))
print(apply_all(["a", "bb"], lambda s: (s, len(s))))
print(group(["apple", "avocado", "banana"], lambda w: w[0]))
print(group((1, 2, 3, 4, 5), lambda n: n % 2 == 0))
print(pick(None, 3), pick("x", "y"))
print(Node(1), Node("a", Node("b")))
print(Node(1) == Node(1), Node("q") == Node("r"))
