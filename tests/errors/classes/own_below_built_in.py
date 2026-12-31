"""Methods of a built-in type that only some objects have themselves, where nothing can ask for them."""

from collections.abc import Callable


class Count(int):
    pass


class OwnCount(Count):
    def bit_length(self) -> int:
        return 42


def bits(count: Count) -> int:
    return count.bit_length()


class Numbers(list[int]):
    pass


class OwnNumbers(Numbers):
    def sort(self, *, key: Callable[[int], int] | None = None, reverse: bool = False) -> None:
        print("own")


def sort(numbers: Numbers) -> None:
    numbers.sort(key=lambda number: -number)


class Mixin:
    def pop(self) -> int:
        return 42


class Both(Numbers, Mixin):
    pass


class Shown:
    def __format__(self, spec: str) -> str:
        return "own"


class Point(complex, Shown):
    pass


print(bits(OwnCount(3)))
sort(OwnNumbers([1, 2]))
print(Both([1, 2]).pop())
print(f"{Point(2.5)}")
