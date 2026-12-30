"""The hash of an object that can contain others of the same class."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import NamedTuple


@dataclass(frozen=True)
class Link:
    number: int
    next: Link | None = None


@dataclass(frozen=True)
class Number:
    value: float


@dataclass(frozen=True)
class Sum:
    left: Node
    right: Node


type Node = Number | Sum


@dataclass(frozen=True)
class Branch:
    size: int
    inner: tuple[Branch, ...] = ()
    seen: int = field(default=0, compare=False)


class Pair(NamedTuple):
    left: int
    right: Pair | None


@dataclass(frozen=True)
class Odd:
    number: int
    even: Even | None


@dataclass(frozen=True)
class Even:
    number: int
    odd: Odd | None


class Named:
    def __init__(self, link: Link) -> None:
        self.link = link

    def __hash__(self) -> int:
        return hash((self.link, 5))


chain = Link(1, Link(2, Link(-3)))
print(hash(chain), hash(Link(1)), hash(chain) == hash(Link(1, Link(2, Link(-3)))), chain == Link(1, Link(2)))

total = Sum(Number(1.5), Sum(Number(2.0), Number(-1.0)))
print(hash(total), hash(total.right), hash(Sum(Number(1.5), total.right)) == hash(total))

tree = Branch(3, (Branch(1), Branch(2, (Branch(0),), 7)), 9)
print(hash(tree), hash(tree) == hash(Branch(3, (Branch(1), Branch(2, (Branch(0),))))))

pair = Pair(1, Pair(2, None))
print(hash(pair), hash(pair) == hash((1, (2, None))), {pair: "a"}[Pair(1, Pair(2, None))])

odd = Odd(1, Even(2, Odd(3, None)))
print(hash(odd), hash(odd.even), hash(Named(chain)))

long = Link(0)
for number in range(150):
    long = Link(number, long)
print(hash(long))
