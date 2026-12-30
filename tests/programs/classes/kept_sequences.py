"""Methods that keep a `Sequence`, with others that replace them."""

from collections.abc import Sequence


class Box:
    def __init__(self) -> None:
        self.items: Sequence[int] = []

    def fill(self, items: Sequence[int]) -> Sequence[int]:
        self.items = items
        return items


class Counting(Box):
    def fill(self, items: Sequence[int]) -> Sequence[int]:
        self.items = items
        return [len(items)]


class Third(Counting):
    def fill(self, items: Sequence[int]) -> Sequence[int]:
        return super().fill(items)


class Row:
    def __init__(self) -> None:
        self.items: Sequence[str] = ()

    def fill(self, items: Sequence[str]) -> Sequence[str]:
        self.items = items
        return items


class Other(Row):
    def fill(self, items: Sequence[str]) -> Sequence[str]:
        return items


for box in (Box(), Counting(), Third()):
    print(box.fill([1, 2]), box.items)
for row in (Row(), Other()):
    print(row.fill(("a", "b")), row.items)
