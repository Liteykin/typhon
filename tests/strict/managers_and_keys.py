"""What can still go wrong around context managers, files, arguments from a list and keys of a dictionary."""

import sys
from collections.abc import Iterator
from contextlib import contextmanager


@contextmanager
def quiet() -> Iterator[None]:
    try:
        yield
    except ValueError:
        print("not a number")


@contextmanager
def read_before(text: str) -> Iterator[int]:
    with quiet():
        print(int(text))
    yield 5


@contextmanager
def read_inside(text: str) -> Iterator[int]:
    with quiet():
        yield int(text)


def show(name: str, tabs: int) -> None:
    try:
        with open(name) as file:
            print(len(file.read()))
    except FileNotFoundError:
        raise
    except OSError:
        print("not allowed")
    print("a\tb".expandtabs(tabs))


def add(a: int, b: int) -> int:
    return a + b


def add_all(numbers: list[int]) -> int:
    return add(*numbers)


class Point:
    def __init__(self, x: float) -> None:
        self.x = x


with read_before("5") as number:
    print(number, int(sys.argv[0][:0]))
with read_inside("6") as number:
    print(number, int(sys.argv[0][:0]))
show("nowhere" + sys.argv[0], 3)
print(add_all([1, 2]))
prices: dict[tuple[str, int], int] = {("a", 1): 5}
print(prices[("a", len(sys.argv))])
weights: dict[tuple[str, float], int] = {("a", 1.5): 5}
print(weights[("a", len(sys.argv) / 2)])
key = ("a", len(sys.argv) / 2)
if key in weights:
    print(weights[key])
point = Point(2.5)
points: dict[Point, int] = {point: 5}
print(points[point])
