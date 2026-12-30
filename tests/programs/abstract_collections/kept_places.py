"""Attributes for several kinds of containers."""

from collections.abc import Iterator, Mapping, Sequence


class Settings(Mapping[str, int]):
    def __init__(self, data: dict[str, int]) -> None:
        self._data = data

    def __getitem__(self, key: str) -> int:
        return self._data[key]

    def __iter__(self) -> Iterator[str]:
        return iter(self._data)

    def __len__(self) -> int:
        return len(self._data)


class Deck(Sequence[int]):
    def __init__(self, *cards: int) -> None:
        self.cards = cards

    def __getitem__(self, at: int) -> int:
        return self.cards[at]

    def __len__(self) -> int:
        return len(self.cards)


def total(costs: Mapping[str, int]) -> int:
    return sum(costs.values()) + len(costs) + costs.get("a", 100) + ("b" in costs)


def first(items: Sequence[int]) -> int:
    return items[0] + items[-1] + len(items) + sum(items)


class Shop:
    def __init__(self, costs: Mapping[str, int], row: Sequence[int]) -> None:
        self.costs = costs
        self.row = row

    def show(self) -> None:
        for name, cost in self.costs.items():
            print(name, cost, self.costs[name])
        for item in self.row:
            print(item, end=" ")
        print(len(self.row), isinstance(self.costs, Settings), self.row[0])


print(total({"a": 1}), total(Settings({"b": 5, "c": 6})))
print(first([1, 2, 3]), first(Deck(4, 5)), first((7, 8)), first(range(3)))
Shop({"x": 1}, [1, 2]).show()
Shop(Settings({"y": 2}), Deck(3, 4)).show()
Shop(Settings({"z": 2}), (5, 6)).show()


class Row:
    def __init__(self, items: Sequence[int]) -> None:
        self.items = items


a, b = Row([1, 2]), Row((3, 4))
print(a.items, b.items, a.items[0] + b.items[1], len(a.items), 3 in b.items, [*b.items, *a.items])
print(a.items == b.items, a.items == [1, 2])
