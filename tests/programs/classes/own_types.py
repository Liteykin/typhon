"""`Self` as a result, in unions and in class methods, and `type[Node]` as a parameter."""

from typing import Self


class Node:
    count = 0

    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        return isinstance(other, type(self)) and self.name == other.name

    def __hash__(self) -> int:
        return hash(self.name)

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *args: object) -> None:
        print("closed", self.name)

    def maybe(self, yes: bool) -> Self | None:
        return self if yes else None

    @property
    def me(self) -> Self:
        return self

    @classmethod
    def named(cls, *names: str) -> list["Node"]:
        return [cls(name) for name in names]

    def kind(self) -> str:
        return self.__class__.__name__.lower()


class Leaf(Node):
    def shout(self) -> str:
        return self.name.upper()


with Leaf("a") as leaf:
    print(leaf.shout(), leaf.me.shout(), leaf.kind())
found = Leaf("b").maybe(True)
print(found.shout() if found else "", Leaf("c").maybe(False) is None)
print(
    Node("a") == Leaf("a"),
    Leaf("a") == Node("a"),
    [n.name for n in Leaf.named("x", "y")],
    [n.kind() for n in Leaf.named("x")],
)


def make[T](kind: type[T], count: int) -> list[T]:
    return [kind() for _ in range(count)]


class Empty:
    def __repr__(self) -> str:
        return "Empty()"


print(make(Empty, 2))


def first[T: Node](kind: type[T], nodes: list[Node]) -> T | None:
    for node in nodes:
        if isinstance(node, kind):
            return node
    return None


got = first(Leaf, [Node("n"), Leaf("l")])
print(got.shout() if got is not None else "none")
seen: dict[type[Node], int] = {}
for node in [Node("a"), Leaf("b"), Leaf("c")]:
    seen[type(node)] = seen.get(type(node), 0) + 1
for kind, count in seen.items():
    print(kind.__name__, count)
print(seen[Leaf], Node in seen, sorted(k.__name__ for k in seen))
which = Leaf if len(seen) > 1 else Node
print(which, which("q").name, f"{which} {which.__name__!r}", str(which))
pairs = [("n", Node), ("l", Leaf)]
for text, kind in pairs:
    print(text, kind(text).kind())
