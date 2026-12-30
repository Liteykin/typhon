"""Circles whose objects have a `__del__` can be freed whenever something is made."""


class Leaf:
    def __init__(self, number: int) -> None:
        self.number = number


class Owner:
    def __init__(self) -> None:
        self.leaf = Leaf(0)


owner = Owner()


class Last:
    count = 0

    def __init__(self, number: int) -> None:
        self.number = number
        self.other: Last | None = None

    def __del__(self) -> None:
        Last.count += 1
        if self.number % 7 == 0:
            owner.leaf = Leaf(self.number)


def circle(number: int) -> None:
    last = Last(number)
    last.other = last


def use(times: int) -> int:
    wrong = 0
    for turn in range(times):
        circle(turn)
        leaf = owner.leaf
        new = [Leaf(-5), Leaf(-5), Leaf(-5)]
        leaf.number += 1
        if leaf.number < 0:
            wrong += 1
        new[0].number = 0
    return wrong


print(use(100000))
print(Last.count > 0)
