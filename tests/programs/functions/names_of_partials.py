"""What the class of a `partial` is called."""

from functools import partial


def add(x: int, y: int) -> int:
    return x + y


one_more = partial(add, 1)
print(one_more(2), type(one_more).__name__, type(one_more).__module__, type(one_more).__qualname__)
