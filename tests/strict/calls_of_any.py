"""Nothing proves that an `Any` can be called, or what it returns."""

import sys
from typing import Any


def size(text: str) -> int:
    return len(text)


things: list[Any] = [size, 5]
thing = things[len(sys.argv) % 2]
print(thing("four"))
if callable(thing):
    print(thing("four"))
length: int = thing("four")
