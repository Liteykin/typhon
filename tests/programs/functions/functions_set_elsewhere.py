"""Functions as the values of variables that other functions set."""

from collections.abc import Callable
def one(x: int) -> int:
    return x + 1
def two(x: int) -> int:
    return x + 2
current: Callable[[int], int] = one
maybe: Callable[[int], int] | None = None
def change() -> None:
    global current, maybe
    current = two
    maybe = one
print(current(1), maybe is None)
change()
print(current(1), current is two, maybe is one)
