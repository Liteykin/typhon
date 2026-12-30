"""A NaN is never equal to itself, not even as a value of a type that contains itself."""

from dataclasses import dataclass


class Own:
    def __eq__(self, other: object) -> bool:
        return isinstance(other, Own)

    def __hash__(self) -> int:
        return 1


@dataclass(frozen=True)
class Named:
    name: str
    value: "Value"


@dataclass(frozen=True)
class Asked:
    own: Own
    value: "Other"


@dataclass(frozen=True)
class Node:
    value: "Tree"
    more: "tuple[Node, ...]" = ()


type Value = float | tuple[Named, Value]
type Other = float | tuple[Asked, Other]
type Tree = float | Node | None
type Row = float | tuple[Row, ...] | tuple[Named, Row]
NAN = float("nan")


def value(n: int) -> Value:
    return NAN if n == 0 else 1.5 if n == 1 else (Named("a", value(n - 1)), 2.5)


def other(n: int) -> Other:
    return NAN if n == 0 else 1.5 if n == 1 else (Asked(Own(), other(n - 1)), 2.5)


def tree(n: int) -> Tree:
    return NAN if n == 0 else 1.5 if n == 1 else None if n == 2 else Node(tree(n - 2), (Node(1.0),))


def row(n: int) -> Row:
    return NAN if n == 0 else 1.5 if n == 1 else (row(n - 1), 2.5, 3.5) if n == 2 else (Named("a", 1.0), row(n - 1))


def values(a: Value, b: Value) -> str:
    return f"{a == b} {a != b} {b == a}"


def others(a: Other, b: Other) -> str:
    return f"{a == b} {a != b} {b == a}"


def trees(a: Tree, b: Tree) -> str:
    return f"{a == b} {a != b} {b == a}"


def rows(a: Row, b: Row) -> str:
    return f"{a == b} {a != b} {b == a}"


def rows_and_values(a: Row, b: Value) -> str:
    return f"{a == b} {a != b} {b == a}"


for n in range(4):
    a, b, c, d = value(n), other(n), tree(n), row(n)
    print(n, a == a, a != a, b == b, b != b, c == c, c != c, d == d, d != d)
    print(values(a, a), others(b, b), trees(c, c), rows(d, d))
    for m in range(1, 4):
        print(m, values(a, value(m)), others(b, other(m)), trees(c, tree(m)), rows(d, row(m)))
        print(a in [value(m)], b in [other(m)], c in [tree(m)], d in [row(m)], rows_and_values(d, value(m)))
