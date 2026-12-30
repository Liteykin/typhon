"""An object with a `__call__` in a place that takes a function is still the object that it was."""

from collections.abc import Callable


class Adder:
    def __call__(self, x: int) -> int:
        return x + 1


class Double(Adder):
    def __call__(self, x: int) -> int:
        return x + 2


def apply(function: Callable[[int], int], x: int) -> int:
    return function(x)


def go(adder: Adder) -> None:
    function: Callable[[int], int] = adder
    print(function(1), apply(adder, 2), apply(function, 3))


go(Adder())
go(Double())
functions: list[Callable[[int], int]] = [Adder(), Double(), abs, lambda x: x * 2]
print([function(4) for function in functions])
print(type(functions[0]).__name__, callable(functions[1]))
