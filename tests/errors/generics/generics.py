"""Type parameters that nothing decides, or that promise more than they know."""

from typing import TypeVar, Generic

T = TypeVar("T")


def first[T](xs: list[T]) -> T:
    return xs[0]


def make[T]() -> list[T]:
    return []


class Stack[T]:
    def __init__(self) -> None:
        self.items: list[T] = []

    def push(self, item: T) -> None:
        self.items.append(item)

    def total(self) -> T:
        result = self.items[0]
        for item in self.items:
            result = result - item
        return result


def longest[T](a: T, b: T) -> T:
    return a if len(a) > len(b) else b


def two[N: (int, float)](a: N, b: N) -> N:
    return a + b


class Shape:
    pass


def draw[S: Shape](s: S) -> S:
    return s


class Wrong(Stack):
    pass


class Other(Shape[int]):
    pass


def bare(s: Stack) -> int:
    return 0


def many(s: Stack[int, str]) -> int:
    return 0


a = Stack()
b = first([])
c = make()
d = Stack[int]()
d.push("x")
e: Stack[str] = Stack[int]()
f = two("a", "b")
g = draw(5)
h = two(1, 2.5)
s = Stack[str]()
s.push("a")
print(s.total())
print(first(5))
i = first
j: Stack[Undefined] = Stack()
k: T = 5
