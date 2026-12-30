"""Classes based on `MutableSet` get the operators and the other methods from there."""

from collections.abc import Iterable, Iterator, MutableSet


class Bag(MutableSet[int]):
    def __init__(self, items: Iterable[int] = ()) -> None:
        self.items: list[int] = []
        for item in items:
            self.add(item)

    def __contains__(self, item: object) -> bool:
        return item in self.items

    def __iter__(self) -> Iterator[int]:
        return iter(self.items)

    def __len__(self) -> int:
        return len(self.items)

    def add(self, item: int) -> None:
        if item not in self.items:
            self.items.append(item)

    def discard(self, item: int) -> None:
        if item in self.items:
            self.items.remove(item)

    def __repr__(self) -> str:
        return f"Bag({self.items})"


a, b = Bag([1, 2, 3]), Bag([3, 4])
print(a & b, a | b, a - b, a ^ b, a <= b, a < a, a >= Bag([1]), a == Bag([3, 2, 1]), a != b, a.isdisjoint(b))
print(a == {1, 2, 3}, a.isdisjoint([7]))
a |= b
print(a, a.pop(), len(a))
a &= Bag([4, 2])
a -= Bag([2])
a ^= Bag([9, 4])
print(a)
a.remove(9)
try:
    a.remove(5)
except KeyError as e:
    print(repr(e))
a.clear()
print(a, not a)
