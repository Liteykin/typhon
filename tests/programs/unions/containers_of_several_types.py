"""What a program does with a value that is a dictionary, a list or an object with such methods."""

from collections.abc import Iterator


class Settings:
    def __init__(self, data: dict[str, int]) -> None:
        self._data = data

    def __getitem__(self, key: str) -> int:
        return self._data[key]

    def __setitem__(self, key: str, value: int) -> None:
        print("set", key, value)
        self._data[key] = value

    def __delitem__(self, key: str) -> None:
        print("delete", key)
        del self._data[key]

    def __contains__(self, key: object) -> bool:
        return key in self._data

    def __iter__(self) -> Iterator[str]:
        return iter(self._data)

    def __len__(self) -> int:
        return len(self._data)

    def get(self, key: str, default: int | None = None) -> int | None:
        return self._data.get(key, default)

    def pop(self, key: str) -> int:
        return self._data.pop(key)

    def keys(self) -> list[str]:
        return list(self._data)


class Deck:
    def __init__(self, cards: list[int]) -> None:
        self._cards = cards

    def __getitem__(self, at: int) -> int:
        return self._cards[at]

    def __len__(self) -> int:
        return len(self._cards)

    def index(self, card: int) -> int:
        return self._cards.index(card)


def read(values: dict[str, int] | Settings, key: str) -> list[int]:
    found = [values[key], len(values)]
    for name in values:
        found.append(values[name] * 2)
    return found + [value for name in sorted(values) if (value := values.get(name)) is not None]


def write(values: dict[str, int] | Settings) -> None:
    values["a"] = 1
    values["a"] += 5
    values["c"] = values["b"] = 3
    del values["b"]
    print(values.get("a"), values.get("z"), values.get("z", None), values.get("z", 7), values.pop("a"))
    print("a" in values, "c" in values, "a" not in values, len(values))


def copy(values: dict[str, int] | Settings) -> None:
    print(dict(values), {**values, "x": 5}, dict(values, y=6), sorted({name.upper() for name in values}))
    all = {"k": 0}
    all.update(values)
    print(all)


def look(cards: list[int] | tuple[int, ...] | Deck) -> None:
    print(cards[0], cards[-1], cards.index(3), 3 in cards, 8 in cards, sum(cards), max(cards))
    print(list(reversed(cards)), list(zip(cards, cards)), list(enumerate(cards)), [*cards, 0])
    first, second, *others = cards
    print(first, second, others, sorted(cards), tuple(cards))


def find(items: list[int] | dict[int, str] | tuple[int, ...], key: int) -> None:
    print(items[key], key in items, [item for item in items], len(items))


def letters(text: str | list[str]) -> None:
    print(text[0], text[1:], text.index("b"), "b" in text, "".join(text), text.count("a"))
    for place, letter in enumerate(reversed(text)):
        print(place, letter, end=" ")
    print()


def replace(items: list[int] | set[int], others: list[int] | tuple[int, ...]) -> None:
    items.clear()
    if isinstance(items, list):
        items.extend(others)
    else:
        items.update(others)
    print(sum(items), max(items), min(others), any(items), list(map(str, items)), others[-1])


def names(values: Settings | dict[str, int] | None) -> list[str]:
    if values is None:
        return []
    return [*values, *(["many"] if "a" in values and "b" in values else [])]


empty: dict[str, int] = {}
for one in (empty, Settings({})):
    write(one)
for other in ({"a": 1}, Settings({"a": 1, "b": 2})):
    print(read(other, "a"), names(other))
    copy(other)
print(names(None))
look([1, 3])
look((4, 3, 5))
look(Deck([3, 9]))
find([1, 2, 3], 1)
find({4: "x"}, 4)
find((7, 8), 1)
letters("abca")
letters(["a", "b", "a"])
replace([1], [2, 3])
replace({1}, (4, 5))
