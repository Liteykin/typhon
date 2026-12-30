"""A class as the function that makes a value."""

from collections.abc import Callable


class Name:
    def __init__(self, text: str) -> None:
        self.text = text


def make[V](x: str, type: Callable[[str], V] | None = None) -> V | None:
    return None if type is None else type(x)


def make2[V](x: str, type: Callable[[str], V]) -> V:
    return type(x)


a = make2("a", Name)
print(a.text)
b = make("a", Name)
print("" if b is None else b.text)
