"""Items, loops and `in` for a value that can be one of several kinds of one generic class."""

from collections.abc import Iterator
from typing import Any


class Box[T]:
    def __init__(self, *items: T) -> None:
        self.items = list(items)

    def __len__(self) -> int:
        return len(self.items)

    def __getitem__(self, index: int) -> T:
        return self.items[index]

    def __contains__(self, item: object) -> bool:
        return any(item == other for other in self.items)

    def __iter__(self) -> Iterator[T]:
        yield from self.items

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Box) or len(self) != len(other):
            return False
        for index in range(len(self)):
            if (self[index],) != (other[index],):
                return False
        return True

    def first(self) -> T:
        return self.items[0]


def show(box: Box[int] | Box[float] | Box[str]) -> None:
    print(len(box), box[0], box.first(), box.items, 1 in box, 1 == box[0], (1,) == (box[0],))
    for item in box:
        print(item, end=" ")
    print()


def main() -> None:
    show(Box(1, 2))
    show(Box(1.0))
    show(Box("a", "b"))
    a: Any = Box(1, 2)
    b: Any = Box(1.0, 2.0)
    print(a == b, a == Box(1, 3), b != Box(1, 2))
    values: list[Any] = [Box(1, 2), "a", Box("a")]
    print(Box(1.0, 2.0) in values, Box("a") in values, Box("b") in values)


main()
