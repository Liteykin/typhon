"""`in`, loops and `reversed` for objects of two classes, lists and dictionaries."""

from collections.abc import Iterator


class Numbers:
    def __init__(self, only: int) -> None:
        self.only = only

    def __contains__(self, item: object) -> bool:
        return item == self.only

    def __iter__(self) -> Iterator[int]:
        return iter([self.only])

    def __reversed__(self) -> Iterator[int]:
        return iter([-self.only])


class Words:
    def __init__(self, first: str) -> None:
        self.first = first

    def __contains__(self, item: object) -> bool:
        return False

    def __iter__(self) -> Iterator[str]:
        return iter([self.first])

    def __reversed__(self) -> Iterator[str]:
        return iter(["last"])


def show(items: Numbers | Words | list[int] | dict[int, int], number: int | float | str) -> None:
    print(1 in items, [item for item in items], [item for item in reversed(items)])
    print(int(number), float(number))


show(Numbers(1), "5")
show(Words("a"), 2.5)
show([1, 2], 1)
show({1: 2, 3: 4}, 7)
