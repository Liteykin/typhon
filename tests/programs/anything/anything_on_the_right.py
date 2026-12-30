"""An object that only knows `__radd__`, on the right of every type of value."""

from typing import Any


class Money:
    def __init__(self, cents: int) -> None:
        self.cents = cents

    def __radd__(self, other: object) -> "Money":
        if isinstance(other, int):
            return Money(self.cents + 100 * other)
        return NotImplemented


def f(a: Any, b: Any) -> None:
    try:
        print(type(a + b).__name__)
    except TypeError as e:
        print(e)


f(1, Money(1))
f("a", Money(1))
f([1], Money(1))
f(Money(1), "x")
f(Money(1), Money(1))
f(None, Money(1))
f((1, 2), Money(1))
f({"a": 1}, Money(1))
f(2.5, Money(1))
