"""Defaults, `field`, `__post_init__` and frozen data classes, also below each other."""

from dataclasses import dataclass, field
from typing import ClassVar, Optional


@dataclass(frozen=True)
class P:
    x: int
    y: int = 0

    def plus(self, o: "P") -> "P":
        return P(self.x + o.x, self.y + o.y)


@dataclass
class Item:
    name: str
    price: float
    tags: list[str] = field(default_factory=list)
    LIMIT: ClassVar[int] = 10
    seen: dict[str, int] = field(default_factory=dict)
    at: P = field(default_factory=lambda: P(1, 2))

    def __post_init__(self) -> None:
        self.name = self.name.strip()
        assert self.price >= 0.0


@dataclass
class Special(Item):
    extra: int = 5
    price: float = 2.5


class Plain(Item):
    pass


class Node:
    def __init__(self, v: int, next: "Optional[Node]" = None) -> None:
        self.v = v
        self.next = next


class Log(Node):
    level = 3
    names = ["a", "b"]

    def __init__(self, v: int) -> None:
        super().__init__(v)
        self.child: Optional["Log"] = None

    def bump(self) -> int:
        Log.level += 1
        return self.level


def main() -> None:
    a = Item(" one ", 1.5)
    b = Item("two", 2.0, ["x"])
    a.tags.append("q")
    a.seen["k"] = 3
    print(a, b)
    c = Special("three")
    c.tags.append("z")
    print(c, c == Special("three", 2.5, ["z"]), c.extra, c.LIMIT, Item.LIMIT)
    d = Plain("four", 4.0)
    print(d, d == Plain("four", 4.0), d != Plain("four", 4.5))
    items: list[Item] = [a, b, c, d]
    print(len(items), items[2] == c, items[0] == items[3], items)
    print(P(1, 2).plus(P(3)), P(1, 2) == P(1, 2))
    n: Node = Log(4)
    print(n.v, n.next is None)
    l = Log(5)
    print(l.bump(), l.bump(), Log.level, l.names, Log.names[0])
    l.child = Log(6)
    l.next = Node(7, l.child)
    print(l.next.v, l.next.next is l.child)


main()
