"""Functions that get their arguments later, also those that only Python knows."""

import atexit
from contextlib import ExitStack


def add(x: int, y: int = 1) -> int:
    print("add", x, y)
    return x + y


names = ["a"]
with ExitStack() as stack:
    stack.callback(print, "last", 1)
    stack.callback(names.append, "b")
    stack.callback(add, 1)
    stack.callback(add, 1, y=5)
print(names)
atexit.register(print, "bye", 1)
atexit.register(add, 2)
atexit.register(add, 2, y=3)
