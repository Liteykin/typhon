import copy
import json
from collections.abc import Generator, Iterator
from types import SimpleNamespace


class Point(SimpleNamespace):
    def __init__(self, x: int) -> None:
        super().__init__(x=x)


def numbers() -> Iterator[int]:
    yield 1


point = Point(3)
print(copy.copy(point), copy.replace(point, x=4))
print(json.dumps(point))
print({point: 1})
point.inner = SimpleNamespace(size=1)
point.inner.size = 2
print(isinstance(numbers(), Generator))
