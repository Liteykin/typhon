"""Names for types inside of other code, as values, and without the types that they need."""

from typing import NewType, TypeAlias

type Tree = int | list[Tree]
type Pair[A, B] = tuple[A, B]
type One[A] = list[A]
UserId = NewType("UserId", int)
Shown: TypeAlias = int | str


def f() -> None:
    type Inner = int
    print(1)


class Box:
    type Inside = int


print(UserId)
print(UserId(1, 2))
print(Tree)
print(Tree(5))


def g(a: Pair) -> None:
    print(a)


def h(a: One) -> None:
    print(a)


def i(a: Pair[int]) -> None:
    print(a)


def j(a: One[int, str]) -> None:
    print(a)


def k(a: Shown[int]) -> None:
    print(a)


both = both_too = NewType("both", int)
