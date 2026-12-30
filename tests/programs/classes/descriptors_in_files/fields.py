"""Descriptors that another file uses."""

from collections.abc import Callable
from typing import Any


class Positive:
    def __set_name__(self, owner: type, name: str) -> None:
        self.name = "_" + name

    def __get__(self, obj: Any, owner: type | None = None) -> float:
        value: float = getattr(obj, self.name)
        return value

    def __set__(self, obj: Any, value: float) -> None:
        if value <= 0:
            raise ValueError(f"{self.name[1:]} has to be positive")
        setattr(obj, self.name, value)


class Bound[O]:
    def __init__(self, function: Callable[[O, int], str]) -> None:
        self.function = function

    def __get__(self, obj: O, owner: type) -> Callable[[int], str]:
        def run(count: int) -> str:
            return self.function(obj, count)

        return run


def positive() -> Positive:
    return Positive()
