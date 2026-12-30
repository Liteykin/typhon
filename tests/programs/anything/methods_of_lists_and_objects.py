# A method that both lists and the objects of a class have, called on what can be either.
from typing import Any


class Year:
    def count(self, number: int) -> int:
        return number * 10


def ask(thing: Year | list[int]) -> int:
    return thing.count(2)


kind: type[Year] = Year
counted: list[Year | list[int]] = [Year(), [1, 2, 2], kind()]
print([thing.count(2) for thing in counted], ask([2]), ask(kind()))
