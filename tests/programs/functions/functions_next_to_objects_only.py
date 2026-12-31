"""A function that goes to an `object` by itself isn't one of the objects that came through a `Callable`."""

from collections.abc import Callable
from typing import Any


class Own:
    def __call__(self, a: str) -> int:
        return 1


class Other:
    def __call__(self, a: int, b: int) -> int:
        return a + b


def direct() -> float:
    return 1.5


def about(value: object) -> str:
    if not isinstance(value, (Own, Other)):
        return "neither"
    return "own" if isinstance(value, (Own, float)) else "other"


def show(of: Callable[..., Any]) -> None:
    print(about(of))


show(Own())
print(about(direct), about(Other()), about(3), about(2.5))
