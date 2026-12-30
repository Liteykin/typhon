"""Attributes that a `__new__` gives the object it made."""

import sys
from typing import Any, Self


class Config:
    _instance: "Config | None" = None

    def __new__(cls) -> "Config":
        if cls._instance is None:
            made = super().__new__(cls)
            made.values = {"debug": "no"}
            made.reads = 0
            cls._instance = made
        return cls._instance

    def get(self, key: str) -> str:
        self.reads += 1
        return self.values.get(key, "?")


Config().values["level"] = "3"
print(Config().get("level"), Config().get("debug"), Config().get("x"), Config().reads)


class Point:
    def __new__(cls, x: int, y: int) -> Self:
        self = super().__new__(cls)
        self.x = x
        self.y = y
        if x > 5:
            self.big = True
        return self

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Point) and (self.x, self.y) == (other.x, other.y)

    def __hash__(self) -> int:
        return hash((self.x, self.y))


class Point3(Point):
    def __new__(cls, x: int, y: int, z: int = 0) -> Self:
        self = super().__new__(cls, x, y)
        self.z = z
        return self


p, q = Point(1, 2), Point3(6, 7, 8)
print(p.x, p.y, q.x, q.y, q.z, q.big, p == Point(1, 2), len({p, Point(1, 2), q}))
try:
    print(p.big)
except AttributeError as e:
    print(e)
print(vars(q), hasattr(p, "big"), getattr(p, "big", None))


class Node:
    def __init__(self, name: str, *children: "Node") -> None:
        self.name = name
        self.children = list(children)

    def copy(self) -> "Node":
        made = Node.__new__(Node)
        made.name = self.name + "'"
        if len(sys.argv) < 5:
            made.children = [child.copy() for child in self.children]
        return made

    @classmethod
    def load(cls, state: dict[str, Any]) -> Self:
        made = cls.__new__(cls)
        made.__dict__.update(state)
        return made


root = Node("a", Node("b"), Node("c", Node("d")))
again = root.copy()
print(again.name, [child.name for child in again.children], again.children[1].children[0].name)
half = object.__new__(Node)
half.name = "half"
try:
    print(half.name, len(half.children))
except AttributeError as e:
    print(e)
print(Node.load({"name": "n"}).name)


class Registry:
    all: dict[str, "Registry"] = {}

    def __new__(cls, name: str) -> "Registry":
        found = cls.all.get(name)
        if found is None:
            found = object.__new__(cls)
            cls.all[name] = found
            print("seen", hasattr(cls.all[name], "count"))
        return found

    def __init__(self, name: str) -> None:
        self.name = name
        if not hasattr(self, "count"):
            self.count = 0
        self.count += 1


print([Registry(n).count for n in "abaacb"])
