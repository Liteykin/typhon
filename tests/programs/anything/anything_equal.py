"""Tuples, lists, dictionaries and sets in an `Any` are equal whatever the types of their items are."""

from typing import Any


def same(a: Any, b: Any) -> None:
    print(a == b, b == a, a in [b], [a] == [b])


p: tuple[int, int] = (1, 2)
q: tuple[int, ...] = (1, 2)
f: tuple[float, float] = (1.0, 2.0)
xs: list[int] = [1, 2]
ys: list[float] = [1.0, 2.0]
same(p, (1, 2))
same(q, (1, 2))
same(p, q)
same(p, f)
same(xs, [1, 2])
same(xs, ys)
same({"a": xs}, {"a": [1, 2]})
same({p: 1}, {(1, 2): 1})
same({1: 2}, {1.0: 2})
same({1, 2}, {1.0, 2.0})
same(p, xs)
same(p, (1, 3))


def rows(first: tuple[int, ...] | tuple[float, float] | None, second: tuple[int, ...] | tuple[float, float]) -> bool:
    return [first] == [second]


print(rows((3, 3), (3.0, 3.0)), rows((3.0, 3.0), (3, 3)), rows((2, 5), (2.0, 5.0)), rows((2, 5, 1), (2.0, 5.0)), rows(None, (1,)))
