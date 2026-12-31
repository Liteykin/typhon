"""Objects whose `__call__` takes the same, where no function gets to an `object`."""

from collections.abc import Callable
from typing import Any


class Own:
    def __call__(self) -> str:
        return "own"


class Below(Own):
    def __call__(self) -> str:
        return "below"


def about(value: object) -> tuple[bool, bool]:
    return isinstance(value, Own), isinstance(value, Below)


def show(of: Callable[..., Any]) -> None:
    print(about(of), of())


show(Own())
show(Below())
