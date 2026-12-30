"""Methods with type parameters in classes that are one of several bases."""

from collections.abc import Callable


class Node:
    def twice[T](self, value: T) -> list[T]:
        print(self.kind(), value)
        return [value, value]

    def kind(self) -> str:
        return "node"

class Loads:
    def __init__(self) -> None:
        self.number = 7

    def load(self) -> int:
        return self.number

class Element(Node):
    pass

class Document(Node, Loads):
    def kind(self) -> str:
        return "document"

nodes: list[Node] = [Element(), Document()]
print(Document().twice("text"))
for node in nodes:
    print(node.twice(5))
    print(node.twice("a"))


class Box[T]:
    def __init__(self, item: T) -> None:
        self.item = item

    def changed[R](self, change: Callable[[T], R]) -> R:
        return change(self.item)


class Named:
    name = "named"

    def __init__(self) -> None:
        self.count = 3


class Both(Box[int], Named):
    def __init__(self, item: int) -> None:
        Box.__init__(self, item)
        Named.__init__(self)


class Below(Both):
    pass


def tell(boxes: list[Box[int]]) -> None:
    for box in boxes:
        print(box.changed(str) + "!", box.changed(lambda number: number / 2), box.changed(lambda number: [number]))


tell([Box(1), Both(2), Below(3)])
print(Below(4).changed(lambda number: number + 1), Both(5).count, Below(6).name)
