"""One new list can't be a list of ints for one name and a list of something else for the next."""

from typing import Any


class Box:
    def __init__(self) -> None:
        self.data: Any = None


numbers: list[int] = []
halves: list[float] = []
table: dict[str, int] = {}
anything: Any = None
box = Box()

# These are fine: nothing in them has to be stored in two ways.
first = second = [1, 2]
numbers = again = [1, 2]
halves = other = []

numbers = halves = [1, 2]
table = anything = {"a": 1}
numbers = box.data = [1, 2]
