"""Generators that go over themselves: trees, permutations and towers of Hanoi."""

from collections.abc import Callable, Iterator


class Node:
    def __init__(self, value: int, left: "Node | None" = None, right: "Node | None" = None) -> None:
        self.value = value
        self.left = left
        self.right = right

    def __iter__(self) -> Iterator[int]:
        if self.left is not None:
            yield from self.left
        yield self.value
        if self.right is not None:
            for x in self.right:
                yield x


def walk(node: Node | None, depth: int = 0) -> Iterator[tuple[int, int]]:
    if node is None:
        return
    yield from walk(node.left, depth + 1)
    yield depth, node.value
    yield from walk(node.right, depth + 1)


def permutations(items: list[str]) -> Iterator[str]:
    if len(items) <= 1:
        yield "".join(items)
        return
    for i in range(len(items)):
        for rest in permutations(items[:i] + items[i + 1 :]):
            yield items[i] + rest


def hanoi(n: int, a: str, b: str, c: str) -> Iterator[tuple[str, str]]:
    if n > 0:
        yield from hanoi(n - 1, a, c, b)
        yield a, b
        yield from hanoi(n - 1, c, b, a)


class Shape:
    def parts(self) -> Iterator[str]:
        yield "shape"


class Square(Shape):
    def __init__(self, size: int) -> None:
        self.size = size

    def parts(self) -> Iterator[str]:
        for i in range(self.size):
            yield f"side {i}"
        yield "end"


class Both(Shape):
    def __init__(self, shapes: list[Shape]) -> None:
        self.shapes = shapes

    def parts(self) -> Iterator[str]:
        for shape in self.shapes:
            for part in shape.parts():
                yield "(" + part + ")"


tree = Node(5, Node(2, Node(1), Node(3)), Node(8, None, Node(9)))
print(list(tree))
for depth, value in walk(tree):
    print(depth, value)
print(sum(tree), max(tree), 3 in list(tree))
print(list(permutations(["a", "b", "c", "d"])))
print(len(list(hanoi(6, "A", "B", "C"))), list(hanoi(2, "A", "B", "C")))
shapes: list[Shape] = [Shape(), Square(2), Both([Shape(), Square(1), Both([Square(1)])])]
for shape in shapes:
    print(list(shape.parts()))
for part in shapes[2].parts():
    print(part)
    if "side" in part:
        break
print(next(shapes[1].parts()), next(iter(walk(None)), (0, 0)))


def lazily(n: int) -> list[Callable[[], int]]:
    return [lambda a=n: len(list(hanoi(a, "x", "y", "z"))), lambda: 3]


if len("abc") == 2:
    v: list[Callable[[], int]] = [lambda a=n: len(list(walk(tree, a))) for n in range(2)]
print("x")
print([get() for get in lazily(3)])
