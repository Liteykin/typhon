"""An attribute of an `Any` that turns out to be a list."""

from typing import Any


class Cat:
    def __init__(self) -> None:
        self.lives = 9


def lives(x: Any) -> Any:
    return x.lives


print(lives(Cat()))
print(lives([1]))
