"""Circles of objects whose classes are below the one that the attributes name."""


class Node:
    def __init__(self, v: int) -> None:
        self.v = v
        self.next: Node | None = None


class Two(Node):
    def __init__(self, v: int) -> None:
        super().__init__(v)
        self.other: Node | None = None
        self.names: list[str] = [str(v)]


class Holder:
    def __init__(self, node: Node) -> None:
        self.node = node


class Three(Two):
    def __init__(self, v: int) -> None:
        super().__init__(v)
        self.holder: Holder | None = None


def go(n: int) -> int:
    total = 0
    for i in range(n):
        a = Two(i)
        a.other = a
        b = Three(i)
        b.holder = Holder(b)
        c = Two(i)
        c.next = b
        b.other = c
        total += a.v + b.v
    return total


print(go(50))


class Base:
    """Can't be in a circle, but objects of the class below can."""

    def __init__(self, number: int) -> None:
        self.number = number


class Linked(Base):
    def __init__(self, number: int) -> None:
        super().__init__(number)
        self.other: Linked | None = None


def linked(number: int) -> Linked:
    first, second = Linked(number), Linked(number + 1)
    first.other, second.other = second, first
    return first


def seen_as_base(rounds: int) -> int:
    total = 0
    for i in range(rounds):
        one: Base = linked(i) if i % 2 else Base(i)
        total += one.number
    return total


print(seen_as_base(10))
