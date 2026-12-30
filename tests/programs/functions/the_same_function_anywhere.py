"""Whether two values are the same function, wherever in the program they were made."""

import sys
from collections.abc import Callable
from typing import Any


def first(x: int) -> int:
    return x + 1


def second(x: int) -> int:
    return x + 2


class Holder:
    def __init__(self, how: Callable[[int], int] | None) -> None:
        self.how = how

    def method(self, x: int) -> int:
        return x


def pick(number: int) -> Callable[[int], int]:
    if number > 5:
        return pick(number - 1)
    return first if number % 2 else second


def maybe(number: int) -> Callable[[int], int] | None:
    return pick(number) if number < 5 else None


def added(by: int) -> Callable[[int], int]:
    return lambda x: x + by


def compare(one: Callable[[int], int], other: Callable[[int], int]) -> tuple[bool, bool]:
    return one is other, one is not other


count = len(sys.argv)
print(pick(count) is first, pick(count) is second, pick(count) is not first, pick(9) is pick(count))
print(compare(first, pick(count)), compare(first, second), compare(pick(2), second))
print(maybe(count) is first, maybe(7) is first, maybe(7) is None, maybe(count) is None, maybe(8) is maybe(9))
print(Holder(first).how is first, Holder(None).how is first, Holder(second).how is first)
three = added(3)
print(three is three, three is added(3), compare(three, three), compare(three, first))
every: list[Callable[[int], int]] = [first, second, three, added(4)]
print([[one is other for other in every] for one in every])
values: dict[str, Callable[[int], int]] = {"a": first, "b": three}
print(values["a"] is first, values["b"] is three, values["a"] is values["b"])
number: int | Callable[[int], int] = first if count else 5
print(number is first, number is second)
something: Any = first
print(something is first, something is second)
