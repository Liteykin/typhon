"""Texts of values of any type, when one of them can be an object without a text."""

from typing import Any


class Node:
    pass


def show(x: Any) -> str:
    return "%s %s" % (type(x).__name__, x if isinstance(x, int) else "-")


print(show(3), show(Node()))
xs: list[Any] = [1, "a", Node()]
print(xs[:2])
print(str(xs[0]), "{}".format(xs[1]))
nested: Any = [[Node()], {"a": 1}] if len(xs) > 5 else "text"
print(nested)
