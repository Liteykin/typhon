"""What is left of a value after a test with several classes can still be an object that is used as a function."""

from collections.abc import Callable
from typing import Any


class Own:
    def __init__(self, x: int) -> None:
        self.x = x

    def __call__(self, a: str) -> int:
        return self.x


class Other:
    def __init__(self, x: str) -> None:
        self.x = x

    def __call__(self) -> str:
        return self.x


class Third:
    def __call__(self, a: int, b: int) -> int:
        return a + b


def plain(a: list[int]) -> int:
    return len(a)


def about(value: object) -> str:
    if not isinstance(value, Own | Other | str):
        return "neither"
    if isinstance(value, (Third, Other)):
        return f"other {value.x}"
    if not isinstance(value, (Own, Third)):
        return "text"
    return f"own {value.x}" if callable(value) else "never"


def matched(value: object) -> str:
    match value:
        case Own() | Other() | int():
            return "a number" if isinstance(value, int) else f"{type(value).__name__} {value.x}"
        case _:
            return "something else"


def show(of: Callable[..., Any]) -> None:
    print(about(of), matched(of))


show(Own(3))
show(Other("x"))
show(Third())
show(plain)
print(about("text"), matched("text"), about(None), matched(5))
print(about(Own(4)), matched(Other("y")))
