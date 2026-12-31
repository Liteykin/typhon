"""The hash of a data class that can have others like it inside, in three ways."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Node:
    next: "Node | None" = None
    more: "tuple[Node, ...]" = ()


type Nodes = Node | tuple[Node, Node]


def pick(n: int) -> Nodes:
    return Node(Node()) if n == 0 else (Node(), Node(Node(), (Node(),)))


for n in range(2):
    print(hash(pick(n)) == hash(pick(n)), pick(n) == pick(n), pick(n) == pick(1 - n), {pick(n): n}[pick(n)])
print(hash(Node()) == hash(Node(None, ())), len({Node(), Node(Node()), Node(None, (Node(),)), Node()}))
print(hash((1, (Node(),))) == hash((1, (Node(),))))
