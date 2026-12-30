"""Names from the command line for objects of classes with type parameters."""

import sys
from typing import Any


class Box[T]:
    def __init__(self, item: T, count: int) -> None:
        self.item = item
        self.count = count


class Below(Box[float]):
    pass


def read(thing: Any, name: str) -> Any:
    return getattr(thing, name, None)


name = "item" if len(sys.argv) < 9 else "count"
print(read(Box("a", 2), name), read(Box(3, 4), name), read(Below(2.5, 1), name), read(3, name))
thing: Any = Box([1], 5)
setattr(thing, "count" if name == "item" else "x", 9)
print(thing.count, read(thing, "count"), hasattr(thing, name))
