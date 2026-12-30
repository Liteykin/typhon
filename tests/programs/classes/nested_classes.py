"""Classes inside of classes, reached from everywhere that Python allows."""

import sys
from dataclasses import dataclass, field
from enum import Enum
from typing import NamedTuple


def first() -> "Stack.Node":
    return Stack.Node(0, None)


class Stack:
    """A stack of linked nodes."""

    LIMIT = 3
    DOUBLE = LIMIT * 2
    NAMES = ["a", "b"]
    COUNT = len(NAMES)

    class Empty(Exception):
        pass

    class Full(Empty):
        def __init__(self, size: int) -> None:
            super().__init__(f"full with {size}")
            self.size = size

    class Node:
        def __init__(self, value: int, below: "Stack.Node | None") -> None:
            self.value = value
            self.below = below
            self.__secret = value * 2

        def secret(self) -> int:
            return self.__secret

    @dataclass(order=True)
    class Point:
        x: int
        y: int = 2

        class Unit(Enum):
            CM = 1
            MM = 2

        unit: Unit = field(default=Unit.CM, compare=False)

    class Pair(NamedTuple):
        a: int
        b: str = "b"

    class Kind(Enum):
        SMALL = "s"
        BIG = "b"

        def shout(self) -> str:
            return self.value.upper()

    def __init__(self, limit: int = DOUBLE, kind: Kind = Kind.SMALL) -> None:
        self.top: Stack.Node | None = None
        self.size = 0
        self.limit = limit
        self.kind = kind
        self.__own = 7

    def push(self, value: int) -> Node:
        if self.size >= self.limit:
            raise self.Full(self.size)
        self.top = self.Node(value, self.top)
        self.size += 1
        return self.top

    def pop(self) -> int:
        if self.top is None:
            raise Stack.Empty("nothing there")
        node, self.top = self.top, self.top.below
        self.size -= 1
        return node.value

    @classmethod
    def lone(cls, value: int) -> Node:
        return cls.Node(value, None)

    class Last:
        """Comes right after a method."""

        def __init__(self) -> None:
            self.name = "last"

    @dataclass
    class After:
        name: str = "after"

    @staticmethod
    def point(x: int) -> Point:
        return Stack.Point(x)

    def own(self) -> int:
        return self.__own


class Below(Stack):
    def make(self) -> Stack.Node:
        return self.Node(5, None)


def main() -> None:
    n = len(sys.argv) + 2
    stack = Stack()
    for i in range(n):
        print(stack.push(i).value, end=" ")
    print(stack.size, Stack.LIMIT, Stack.DOUBLE, Stack.COUNT, stack.own())
    try:
        for i in range(10):
            stack.push(i)
    except Stack.Full as error:
        print(type(error).__name__, error, error.size, repr(error))
    try:
        while True:
            print(stack.pop(), end=" ")
    except Stack.Empty as error:
        print(repr(error), error)
    point = stack.point(n)
    print(point, repr(point), point < Stack.Point(4, 1), point == Stack.Point(n))
    print([Stack.Pair(1), Stack.Pair(2, "c")], Stack.Pair(n))
    print(stack.kind, repr(stack.kind), stack.kind.shout(), Stack.Kind("b"), [k.name for k in Stack.Kind])
    print(Stack.lone(4).secret(), first().value, Below().make().value)
    print(Stack.Point.Unit.MM, point.unit, repr(point.unit))
    print(type(point), type(first()), type(point).__name__)
    match point:
        case Stack.Point(x=3, y=y):
            print("three", y)
        case Stack.Point(unit=Stack.Point.Unit.CM):
            print("cm")
        case _:
            print("other")
    print(isinstance(point, Stack.Point), isinstance(first(), Stack.Node))
    print(Stack.Last().name, Stack.After())
    nodes: list[Stack.Node] = [first(), Stack.lone(2)]
    print(sum(node.value for node in nodes))


main()
