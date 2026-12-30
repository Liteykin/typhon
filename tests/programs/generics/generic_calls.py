"""Which types a call gives to a generic function or class, from a bound, a default or its arguments."""

from collections.abc import Callable
from dataclasses import dataclass


class Shape:
    name = "shape"

    def area(self) -> float:
        return 0.0


class Square(Shape):
    name = "square"

    def __init__(self, side: float) -> None:
        self.side = side

    def area(self) -> float:
        return self.side * self.side


def largest[S: Shape](shapes: list[S]) -> S:
    best = shapes[0]
    for shape in shapes[1:]:
        if shape.area() > best.area():
            best = shape
    return best


print(largest([Square(1.0), Square(3.0), Square(2.0)]).side)
print(largest([Shape(), Square(3.0)]).area())


class Registry[T = int]:
    made = 0

    def __init__(self) -> None:
        Registry.made += 1
        self.items: dict[str, T] = {}

    def add(self, name: str, item: T) -> "Registry[T]":
        self.items[name] = item
        return self


r = Registry().add("a", 1).add("b", 2)
q = Registry[str]().add("a", "x")
print(r.items, q.items, Registry.made)


class Cache[K, V]:
    def __init__(self, make: Callable[[K], V]) -> None:
        self.make = make
        self.known: dict[K, V] = {}
        self.misses = 0

    def __getitem__(self, key: K) -> V:
        if key not in self.known:
            self.misses += 1
            self.known[key] = self.make(key)
        return self.known[key]


squares = Cache[int, int](lambda n: n * n)
print(squares[4], squares[4], squares.misses)


def length(text: str) -> int:
    return len(text)


lengths = Cache(length)
print(lengths["four"], lengths.misses)


@dataclass(frozen=True, order=True)
class Point[N: (int, float)]:
    x: N
    y: N

    def plus(self, other: "Point[N]") -> "Point[N]":
        return Point(self.x + other.x, self.y + other.y)


print(Point(1, 2).plus(Point(3, 4)), Point(1.5, 2.5).plus(Point(0.5, 0.5)))
print(Point(1, 2) < Point(1, 3), {Point(1, 2): "a"}[Point(1, 2)], sorted([Point(2, 1), Point(1, 9)]))


class Queue[T]:
    def __init__(self, *items: T) -> None:
        self.items = list(items)

    def __iter__(self) -> "QueueIter[T]":
        return QueueIter(self)


class QueueIter[T]:
    def __init__(self, queue: Queue[T]) -> None:
        self.queue = queue
        self.at = 0

    def __iter__(self) -> "QueueIter[T]":
        return self

    def __next__(self) -> T:
        if self.at >= len(self.queue.items):
            raise StopIteration
        self.at += 1
        return self.queue.items[self.at - 1]


for word in Queue("a", "b"):
    print(word)
print([n + 1 for n in Queue(1, 2, 3)])
print(sum(Queue(1, 2, 3)))


def both[T](a: T, b: T) -> list[T]:
    return [a, b]


print(both(1, None), both(Shape(), Square(2.0))[1].area())
print(type(r).__name__)


class Error[T](Exception):
    def __init__(self, data: T) -> None:
        super().__init__(f"error with {data}")
        self.data = data


try:
    raise Error(5)
except Error as e:
    print(e)
