"""Calls of a method that isn't the same in all classes that an object can have."""

from typing import Any


class Door:
    def open(self, key: int) -> int:
        return key

    def close(self, slowly: int, times: int = 1) -> int:
        return slowly


class Window:
    def open(self, key: str) -> int:
        return len(key)

    def close(self, slowly: int, times: int = 1) -> int:
        return slowly


def use(thing: Door | Window, anything: Any) -> None:
    print(thing.close(1), thing.close(1, times=2))
    print(thing.open(5))
    print(anything.open(5), anything.open(key=5))


use(Door(), Door())
