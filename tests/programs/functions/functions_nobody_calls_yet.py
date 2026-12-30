"""Functions that nobody calls compile, also for a class that has no classes below it yet."""

from abc import ABC, abstractmethod
from collections.abc import Callable, Sequence


class Animal(ABC):
    @abstractmethod
    def legs(self) -> int: ...


def mean(animals: Sequence[Animal]) -> int:
    total = 0
    for animal in animals:
        total += animal.legs()
    return total // len(animals)


def first(steps: list[Callable[[str], str]], text: str) -> str:
    for step in steps:
        text = step(text)
    return steps[0](text)


print("nobody uses them yet")
