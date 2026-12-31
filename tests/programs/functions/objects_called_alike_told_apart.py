"""`isinstance` tells objects apart whose `__call__` takes the same, next to functions."""

from collections.abc import Callable
from typing import Any


class Own:
    def __call__(self) -> str:
        return "own"


class Below(Own):
    def __call__(self) -> str:
        return "below"


class Other:
    def __call__(self) -> str:
        return "other"


def plain(x: str) -> str:
    return x


def direct() -> int:
    return 1


def about(value: object) -> str:
    if isinstance(value, Below):
        return "Below"
    if isinstance(value, Own):
        return "Own"
    return "Other" if isinstance(value, Other) else "no object"


def show(of: Callable[..., Any]) -> None:
    print(about(of))


show(Own())
show(Below())
show(Other())
show(plain)
print(about(direct))
