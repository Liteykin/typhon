"""Values and objects as bytes, and back."""

import pickle
import sys
from dataclasses import dataclass, field
from io import BytesIO
from typing import NamedTuple


class Point(NamedTuple):
    x: int
    y: float


class Pair(NamedTuple):
    one: str
    two: list[int]
    three: None | int
    four: bool


@dataclass
class Item:
    name: str
    price: float
    tags: list[str] = field(default_factory=list)


class Node:
    def __init__(self, value: int, next: "Node | None" = None) -> None:
        self.value = value
        self.next = next
        self.__hidden = value * 2

    def hidden(self) -> int:
        return self.__hidden


class Shape:
    def __init__(self, name: str) -> None:
        self.name = name

    def area(self) -> float:
        return 0.0


class Circle(Shape):
    def __init__(self, r: float) -> None:
        super().__init__("circle")
        self.r = r

    def area(self) -> float:
        return 3 * self.r**2


class Empty:
    pass


def show(data: bytes) -> None:
    print(len(data), data)


n = len(sys.argv)

# The bytes are the same as those of CPython.
for protocol in (None, 5, 4, 3, 2, -1):
    show(pickle.dumps([n, -n, 255, 256, 65535, 65536, 2**31 - 1, 2**31, -(2**31), -(2**31) - 1, 2**63, -(2**63) - 1], protocol))
    show(pickle.dumps({"a": 1.5, "b": -0.0, "c": float("inf")}, protocol))
    show(pickle.dumps((None, True, False, "", "x", "ä€😀", b"", b"x", b"some bytes"), protocol))
    show(pickle.dumps([(), (n,), (n, 2), (n, 2, 3), (n, 2, 3, 4)], protocol))
    show(pickle.dumps(([[]], [{}], {n: {2: [3]}}), protocol))
    show(pickle.dumps(Point(n, 2.5), protocol))
    show(pickle.dumps(Pair("p", [n], None, True), protocol))
    show(pickle.dumps([Item("tea", 2.5, ["hot", "wet"]), Item("ice", 1.0)], protocol))
    show(pickle.dumps(Node(1, Node(2)), protocol))
    show(pickle.dumps(Empty(), protocol))
    show(pickle.dumps(frozenset([n]), protocol))
    show(pickle.dumps({n, 2, 3}, protocol))
show(pickle.dumps(bytearray(b"abc")))
show(pickle.dumps(bytearray(b"abc"), 3))
print([len(pickle.dumps(list(range(count)))) for count in (0, 1, 2, 999, 1000, 1001, 2000, 2001)])
print([len(pickle.dumps(dict.fromkeys(range(count), n))) for count in (0, 1, 2, 999, 1000, 1001, 2000, 2001)])
print([len(pickle.dumps(set(range(count)))) for count in (0, 1, 2, 999, 1000, 1001, 2000, 2001)])
print([len(pickle.dumps(["ab" * count, "c"])) for count in (10, 127, 128, 32767, 32768, 40000)])
print([len(pickle.dumps(list(range(10**6, 10**6 + count)))) for count in (13000, 14000, 30000)])

# What goes in comes out.
numbers: list[int] = pickle.loads(pickle.dumps([n, 2**100, -(2**200), 0, -1, -128, -129, 255, -(2**63), 2**64 - 1]))
print(numbers)
prices: dict[str, float] = pickle.loads(pickle.dumps({"a": 0.5, "b": n / 3}))
print(prices)
grid: dict[tuple[int, int], set[str]] = pickle.loads(pickle.dumps({(n, 2): {"x"}, (2**70, 3): set()}))
print(grid)
mixed: tuple[int, str | None, list[int | str], bytes, frozenset[int]] = pickle.loads(
    pickle.dumps((n, None, [1, "two"], b"\x00\xff", frozenset([4])))
)
print(mixed)
point: Point = pickle.loads(pickle.dumps(Point(n, 2.0), 2))
print(point, point.x + point.y)
items: list[Item] = pickle.loads(pickle.dumps([Item("tea", 2.5, ["hot"]), Item("ice", 1.0)]))
print(items, items[0] == Item("tea", 2.5, ["hot"]))
node: Node = pickle.loads(pickle.dumps(Node(1, Node(2, Node(3)))))
print(node.value, node.hidden(), node.next.hidden() if node.next else 0)
shapes: list[Shape] = pickle.loads(pickle.dumps([Circle(2.0), Shape("dot"), Circle(0.5)]))
print([(type(shape).__name__, shape.name, shape.area()) for shape in shapes])

# Objects that are there twice are the same one afterwards, and circles stay circles.
twice = [n]
both: list[list[int]] = pickle.loads(pickle.dumps([twice, twice, [n]]))
both[0].append(5)
print(both, both[0] is both[1], both[1] is both[2])
ring = Node(7)
ring.next = ring
ring_again: Node = pickle.loads(pickle.dumps(ring))
print(ring_again.next is ring_again)

# Files can have several, one after the other.
file = BytesIO()
for index in range(3):
    pickle.dump([index] * index, file)
pickle.dump("the end", file, protocol=4)
print(file.tell())
file.seek(0)
while True:
    try:
        part: list[int] | str = pickle.load(file)
    except EOFError as error:
        print("EOFError", error)
        break
    print(part, file.tell())

# Data that isn't a pickle.
good = pickle.dumps([n, "abc", (1.5, None)])
for data in (
    b"", b"hello", b"\x00", b"'", b"\\", b".", b"\x80\x06.", good[:-1], good[:5], good[:20], b"\x80\x05]\x94h\x07.",
    b"\x80\x04(.", b"\x80\x04a.", b"\x80\x04e.", b"\x80\x04]K\x01K\x02\x86", b"\xff",
):  # fmt: skip
    try:
        found: list[int] = pickle.loads(data)
        print(found)
    except (pickle.UnpicklingError, EOFError, ValueError) as error:
        print(type(error).__name__, error)
try:
    pickle.dumps(1, 6)
except ValueError as error:
    print(error)
print(pickle.HIGHEST_PROTOCOL, pickle.DEFAULT_PROTOCOL)
