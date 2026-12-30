"""Things that need to know the class of an object, where it is only clear while the program runs."""

from dataclasses import dataclass, replace


@dataclass
class Item:
    price: int


@dataclass
class Offer(Item):
    until: int = 1


class Tool:
    def __init__(self, size: int) -> None:
        self.size = size


class Hammer(Tool):
    def __init__(self) -> None:
        super().__init__(1)


def make(kind: type[Tool]) -> Tool:
    return kind(5)


def pick(cheap: bool) -> Item:
    return Item(1) if cheap else Offer(2)


print(replace(pick(False), price=9), type(Item).__name__)
print(make(Tool).size)
