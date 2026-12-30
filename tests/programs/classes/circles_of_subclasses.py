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
