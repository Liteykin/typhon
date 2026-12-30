"""A `__del__` that lets go of others at the end of an `except`."""
import sys


class Leaf:
    def __init__(self, number: int) -> None:
        self.number = number


class Owner:
    def __init__(self) -> None:
        self.leaf = Leaf(0)


owner = Owner()


class Last:
    def __init__(self, number: int) -> None:
        self.number = number

    def __del__(self) -> None:
        print("end", self.number)
        owner.leaf = Leaf(self.number)


class Odd(Exception):
    def __init__(self, last: Last) -> None:
        super().__init__("odd")
        self.last = last


def fails(number: int) -> None:
    last = Last(number)
    if number:
        raise ValueError(last.number)


def left_behind(number: int) -> int:
    try:
        fails(number)
        return 0
    except ValueError:
        leaf = owner.leaf
        print("caught")
    new = [Leaf(5), Leaf(6)]
    leaf.number += 1
    return leaf.number * 100 + owner.leaf.number + new[0].number * 10000 + new[1].number * 1000000


def in_exception(number: int) -> int:
    try:
        raise Odd(Last(number))
    except Odd as error:
        leaf = owner.leaf
        print("caught", error.last.number)
    new = [Leaf(5), Leaf(6)]
    leaf.number += 1
    return leaf.number * 100 + owner.leaf.number + new[0].number * 10000 + new[1].number * 1000000


n = len(sys.argv)
print(left_behind(n), left_behind(n + 1), left_behind(n + 2))
print(in_exception(n), in_exception(n + 1), in_exception(n + 2))
