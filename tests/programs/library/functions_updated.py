"""update_wrapper, partialmethod and places that partial leaves open."""

import functools
import sys
from functools import Placeholder as _, partial, partialmethod, update_wrapper, WRAPPER_ASSIGNMENTS, WRAPPER_UPDATES
from typing import Callable

print(WRAPPER_ASSIGNMENTS, WRAPPER_UPDATES, _)


class Cell:
    def __init__(self) -> None:
        self.alive = False
        self.size = 0

    def set_state(self, state: bool, size: int = 1, *, note: str = "-") -> str:
        self.alive = state
        self.size = size
        return f"{state} {size} {note}"

    set_alive = partialmethod(set_state, True)
    set_dead = functools.partialmethod(set_state, False, note="dead")
    set_big = partialmethod(set_state, size=100)


c = Cell()
print(c.set_alive(), c.alive, c.set_dead(), c.alive, c.set_alive(5), c.set_dead(3, note="x"), c.set_alive(note="y"))
print(c.set_big(True), c.set_big(False, size=2))


def logged(function: Callable[[int], int]) -> Callable[[int], int]:
    def wrapper(x: int) -> int:
        print("call", x)
        return function(x)

    return update_wrapper(wrapper, function)


def counted(function: Callable[[int], int]) -> Callable[[int], int]:
    def wrapper(x: int) -> int:
        return function(x) + 1

    functools.update_wrapper(wrapper, function)
    return wrapper


@logged
def double(x: int) -> int:
    return x * 2


@counted
def triple(x: int) -> int:
    return x * 3


print(double(4), double.__name__, triple(2), triple.__name__)


def show(a: int, b: str, c: float) -> str:
    return f"{a} {b} {c}"


second = partial(show, _, "b")
print(second(1, 2.5), second(3, 4.5))
third = partial(show, _, _, 9.5)
print(third(len(sys.argv), "z"))
for f in [partial(show, 1, _, 1.5), partial(show, 2, _, 2.5)]:
    print(f("q"))
