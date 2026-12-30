"""Classes based on `Sequence` and `MutableSequence` get the other methods from there."""

from collections.abc import MutableSequence, Sequence


class Deck(Sequence[int]):
    def __init__(self, n: int) -> None:
        self.n = n

    def __getitem__(self, at: int) -> int:
        if not 0 <= at < self.n:
            raise IndexError(at)
        return at * at

    def __len__(self) -> int:
        return self.n


d = Deck(4)
print(len(d), d[2], list(d), 9 in d, d.index(4), d.count(1), list(reversed(d)))


class Row(MutableSequence[str]):
    def __init__(self, *items: str) -> None:
        self.items = list(items)

    def __getitem__(self, at: int) -> str:
        return self.items[at]

    def __setitem__(self, at: int, item: str) -> None:
        self.items[at] = item

    def __delitem__(self, at: int) -> None:
        del self.items[at]

    def __len__(self) -> int:
        return len(self.items)

    def insert(self, at: int, item: str) -> None:
        self.items.insert(at, item)


row = Row("a", "b", "c")
row.append("d")
row.extend(["e", "f"])
row += ["g"]
row.reverse()
print(list(row), row.pop(), row.pop(0), row.index("c"), row.count("c"), "e" in row, list(reversed(row)))
row.remove("c")
row[0] = "z"
print(list(row), len(row))
try:
    row.index("nothing")
except ValueError as e:
    print(repr(e))
row.clear()
print(len(row))
