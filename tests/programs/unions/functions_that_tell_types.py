"""A function that says what its argument is: `TypeIs` and `TypeGuard`."""
import typing
from typing import Any, Callable, TypeGuard, TypeIs


class Shape:
    def __init__(self, name: str) -> None:
        self.name = name


class Circle(Shape):
    def __init__(self, radius: float) -> None:
        super().__init__("circle")
        self.radius = radius


class Parser:
    def is_number(self, token: int | str) -> TypeIs[int]:
        return isinstance(token, int)

    @staticmethod
    def is_word(token: int | str) -> TypeIs[str]:
        return isinstance(token, str)

    def read(self, token: int | str) -> str:
        if self.is_number(token):
            return f"number {token + 1}"
        return f"word {token.upper()}"


def is_text(value: object) -> TypeIs[str]:
    return isinstance(value, str)


def is_circle(shape: Shape) -> TypeGuard[Circle]:
    return isinstance(shape, Circle) and shape.radius > 1.0


def is_there(value: str | None) -> TypeGuard[str]:
    return value is not None and value != ""


def is_short(value: int | str | None) -> typing.TypeIs[str | None]:
    return value is None or isinstance(value, str)


def show(value: object) -> str:
    if is_text(value):
        return value.upper()
    return repr(value)


def area(shape: Shape) -> float:
    if not is_circle(shape):
        return 0.0
    return shape.radius * shape.radius * 3.0


def first(values: list[int | str]) -> int:
    total = 0
    for value in values:
        total += len(value) if is_text(value) else value
    return total


def length(value: str | None) -> int:
    return len(value) if is_there(value) else -1


def kind(value: int | str | None) -> str:
    if not is_short(value):
        return f"number {value * 2}"
    return "nothing" if value is None else value + "!"


def count(values: list[Any], test: Callable[[object], TypeIs[str]]) -> int:
    return len([value for value in values if test(value)])


def main() -> None:
    print(show("abc"), show(12), show([1, 2]), show(None))
    print(area(Circle(2.0)), area(Circle(0.5)), area(Shape("line")))
    print(first([1, "four", 2, "x"]))
    print(length("four"), length(""), length(None))
    print(kind(4), kind("four"), kind(None))
    parser = Parser()
    print(parser.read(4), parser.read("four"), Parser.is_word("a"), parser.is_word(1))
    print(count(["a", 1, None, "b"], is_text))


main()
