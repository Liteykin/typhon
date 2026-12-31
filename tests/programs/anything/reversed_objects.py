"""`reversed` with values that are an `Any`, where some classes have an own `__reversed__`."""

import json
from collections.abc import Iterator
from typing import Any


class Own:
    def __init__(self, name: str) -> None:
        self.name = name

    def __reversed__(self) -> Iterator[str]:
        yield "own"
        yield self.name


class Table(dict[str, int]):
    def __reversed__(self) -> Iterator[str]:
        return iter(["table"])


class Lower(Table):
    def __reversed__(self) -> Iterator[str]:
        return iter(["lower"])


class Tail:
    def __init__(self, back: Any) -> None:
        self.back = back

    def show(self) -> list[Any]:
        return list(reversed(self.back))


def show(x: Any) -> None:
    print(list(reversed(x)))


for x in [Own("a"), Table(a=1, b=2), Lower(a=1), [1, 2]]:
    show(x)
data = json.loads('{"a": [1, 2, [3, 4]], "b": "text", "c": 5}')
show(data["a"])
show(data["a"][2])
show(data["b"])
show(data)
for key in reversed(data):
    print(key)
for deep in reversed(data["a"]):
    print(deep)
try:
    show(data["c"])
except TypeError as error:
    print(error)
print(Tail([1, 2]).show(), Tail("ab").show(), Tail(Own("t")).show())
if isinstance(data, dict):
    print(list(reversed(data)))
print(sorted(reversed(data["a"][:2])), ",".join(reversed(data["b"])), sum(reversed([1, 2])))
