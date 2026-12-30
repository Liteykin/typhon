"""Mixins that keep themselves, private names, methods with type parameters."""
from __future__ import annotations
import sys
from collections.abc import Callable


class Node:
    def __init__(self) -> None:
        super().__init__()
        self.children: list[Node] = []
        self.parent: Node | None = None

    def add(self, other: Node) -> Node:
        self.children.append(other)
        other.parent = self
        return self

    def all(self) -> list[Node]:
        found = [self]
        for child in self.children:
            found += child.all()
        return found

    def apply[R](self, f: Callable[[Node], R]) -> list[R]:
        return [f(child) for child in self.children]


class Left:
    def __init__(self) -> None:
        super().__init__()
        self.__name = "left"

    def left(self) -> str:
        return self.__name

    def pick[T](self, a: T, b: T) -> T:
        return a


class Right:
    def __init__(self) -> None:
        super().__init__()
        self.__title = "right"

    def right(self) -> str:
        return self.__title


class Both(Left, Right, Node):
    def __init__(self, n: int) -> None:
        super().__init__()
        self.n = n

    def names(self) -> str:
        return self.left() + self.right()


n = len(sys.argv)
a, b = Both(n), Both(n + 1)
a.add(b).add(Node())
print(a.names(), len(a.all()), a.pick(1, 2), a.pick("x", "y"), a.children[0] is b, b.parent is a)
print(a.apply(lambda node: len(node.children)))
for node in a.all():
    print(type(node).__name__, isinstance(node, Left), node.n if isinstance(node, Both) else 0)
nodes: list[Node] = [a, b, *a.children]
print(len(nodes), len({id(node) for node in nodes}))
