"""`__eq__` that leaves the test to another function, that only takes its own class, and that is
asked about things of other types in lists.
"""

from __future__ import annotations

import sys
from dataclasses import dataclass


class Node:
    def __init__(self, name: str) -> None:
        self.name = name

    @staticmethod
    def get_name(obj: object) -> str:
        if isinstance(obj, Node):
            return obj.name
        if isinstance(obj, str):
            return obj
        return ""

    def __eq__(self, obj: object) -> bool:
        return self.name == self.get_name(obj)

    def __ne__(self, obj: object) -> bool:
        return self.name != self.get_name(obj)

    def __hash__(self) -> int:
        return hash(self.name)


class Edge:
    def __init__(self, source: Node, target: Node) -> None:
        self.source = source
        self.target = target

    def __eq__(self, obj: object) -> bool:
        if isinstance(obj, Edge):
            return obj.source == self.source and obj.target == self.target
        return False


class Graph:
    def __init__(self) -> None:
        self.nodes: list[Node] = []
        self.edges: list[Edge] = []
        self.near: dict[Node, list[Node]] = {}

    def add(self, name: str) -> Node:
        node = Node(name)
        if node in self.nodes:
            return self.nodes[self.nodes.index(node)]
        self.nodes.append(node)
        self.near[node] = []
        return node


g = Graph()
a, b = g.add("a"), g.add("b")
g.near[a].append(b)
print(g.add("a") is a, len(g.nodes), a == b, a != b, a == "a", a != "b", Edge(a, b) == Edge(a, b))


class Tag:
    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: object) -> bool:
        if isinstance(other, str):
            return self.name == other
        return isinstance(other, Tag) and other.name == self.name


tags = [Tag(x) for x in ["a", "b", "a", *sys.argv[1:]]]
print(
    "a" in tags,
    "z" in tags,
    "z" not in tags,
    tags.index("b"),
    tags.count("a"),
    Tag("b") in ["a", "b"],
    ["a", "b"].index(Tag("b")),
)
tags.remove("a")
print([t.name for t in tags], "a" in (tags[0], tags[1]), tags[0] == "b", "b" != tags[0])
try:
    tags.remove("q")
except ValueError as e:
    print(e)
try:
    print(tags.index("q"))
except ValueError as e:
    print(e)


class OwnNode:
    def __init__(self, name: str) -> None:
        self.name = name

    def __eq__(self, other: "OwnNode") -> bool:
        return self.name == other.name

    def __hash__(self) -> int:
        return hash(self.name)


class OwnEdge:
    def __init__(self, a: OwnNode, b: OwnNode) -> None:
        self.a, self.b = a, b

    def __eq__(self, other: object) -> bool:
        if isinstance(other, OwnEdge):
            return self.a == other.a and self.b == other.b
        return False

    def __ne__(self, other: object) -> bool:
        return not self == other


@dataclass
class Point:
    x: int
    y: int


@dataclass(frozen=True)
class Spot:
    x: int


EMPTY = object()


class Table:
    def __init__(self, size: int) -> None:
        self.keys: list[object] = [EMPTY] * size
        self.values: list[object] = [EMPTY] * size

    def put(self, key: object, value: object) -> None:
        for i, old in enumerate(self.keys):
            if old is EMPTY or old == key:
                self.keys[i], self.values[i] = key, value
                return

    def get(self, key: object) -> object:
        for old, value in zip(self.keys, self.values):
            if old == key:
                return value
            if old != key and old is EMPTY:
                return None
        return None


n = len(sys.argv)
c, d = OwnNode("a"), OwnNode("b" * n)
table = Table(9)
table.put("x", 1)
table.put(OwnEdge(c, d), 2)
table.put(Point(1, n), 3)
table.put(Spot(n), "spot")
table.put(2, OwnEdge(d, c))
print(table.get("x"), table.get(OwnEdge(c, OwnNode("b"))), table.get(Point(1, 1)), table.get(Spot(1)), table.get(3))
print(table.get(2) == OwnEdge(d, c), table.get(2) != OwnEdge(d, d), table.get(2) != EMPTY, table.get(2) == EMPTY)
print(c == OwnNode("a"), c != d, {c: 1, d: 2}[OwnNode("a")], c in [d, c], [d, c].index(OwnNode("a")))
print(EMPTY in table.keys, table.keys.index(EMPTY), table.values.count(EMPTY), EMPTY == EMPTY, EMPTY != object())
