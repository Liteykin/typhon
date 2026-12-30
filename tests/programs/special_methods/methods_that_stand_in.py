"""What Python asks if a class doesn't have the special method for something."""

from collections.abc import Iterator


class Settings:
    def __init__(self, data: dict[str, int]) -> None:
        self._data = data

    def __getitem__(self, key: str) -> int:
        print("get", key)
        return self._data[key]

    def keys(self) -> list[str]:
        print("keys")
        return list(self._data)


class Deck:
    def __init__(self, cards: list[int]) -> None:
        self._cards = cards

    def __getitem__(self, at: int) -> int:
        return self._cards[at]


class Counted(Deck):
    def __len__(self) -> int:
        return len(self._cards)


class Until:
    def __getitem__(self, at: int) -> str:
        if at == 3:
            raise StopIteration
        return "abcdef"[at]


class Bag:
    def __init__(self, items: list[int]) -> None:
        self._items = items

    def __iter__(self) -> Iterator[int]:
        for item in self._items:
            print("look at", item)
            yield item


class Either:
    def __init__(self, names: dict[str, int], numbers: list[int]) -> None:
        self._names = names
        self._numbers = numbers

    def __contains__(self, item: object) -> bool:
        return item in self._names or item in self._numbers


settings = Settings({"a": 1, "b": 2})
print(dict(settings))
print({**settings, "x": 5}, dict(settings, y=6))
merged = {"q": 1}
merged.update(settings)
print(merged)

deck = Deck([3, 1, 2])
for card in deck:
    print(card, end=" ")
print(list(deck), sorted(deck), sum(deck), max(deck), 3 in deck, 9 in deck, 9 not in deck)
a, b, c = deck
print(a, b, c, [card + 1 for card in deck], *deck)
print(list(reversed(Counted([3, 1, 2]))), [x for x in Until()], "".join(Until()), "b" in Until())

bag = Bag([1, 2, 3])
print(2 in bag)
print(5 not in bag)

either = Either({"a": 1}, [4])
print("a" in either, "b" in either, 3 in either, 4 in either, None in either, (1, 2) in either)
