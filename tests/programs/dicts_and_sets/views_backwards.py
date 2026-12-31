"""`reversed` of a dictionary and its keys, values and entries, in loops, in calls and as a value."""

import json
from collections import Counter, OrderedDict, defaultdict
from collections.abc import Iterable, Iterator, Mapping
from types import MappingProxyType
from typing import Any, TypedDict


class Film(TypedDict):
    name: str
    year: int


class Prices(dict[str, int]):
    pass


class Holder[T]:
    def __init__(self, parts: dict[str, T]) -> None:
        self.parts = parts

    def last(self) -> tuple[str, T]:
        return next(reversed(self.parts.items()))


def make(count: int) -> dict[str, str]:
    return {f"key {i}": f"value {i}" for i in range(count)}


def loops() -> None:
    texts = make(4)
    for key, text in reversed(texts.items()):
        print(key, text)
    for key in reversed(texts.keys()):
        texts[key] += "!"
    for text in reversed(texts.values()):
        print(text)
    for key in reversed(texts):
        print(key)
    del texts["key 2"]
    texts["key 1"] = "another"
    for place, (key, text) in enumerate(reversed(texts.items())):
        print(place, key, text)
    for (left, _), right in zip(texts.items(), reversed(texts.keys())):
        print(left, right)
    for key, text in reversed(make(2).items()):
        print(key, text)


def calls() -> None:
    numbers = {"a": 1, "b": 2, "c": 3}
    print(list(reversed(numbers.items())), list(reversed(numbers.keys())), list(reversed(numbers.values())))
    print(tuple(reversed(numbers.values())), dict(reversed(numbers.items())), sum(reversed(numbers.values())))
    print("".join(reversed(numbers.keys())), min(reversed(numbers.values())), sorted(reversed(numbers.items())))
    print(("a", 1) in reversed(numbers.items()), 9 in reversed(numbers.values()), *reversed(numbers.keys()))
    first, *others = reversed(numbers.items())
    print(first, others, [key for key, number in reversed(numbers.items()) if number > 1])
    late = (key * number for key, number in reversed(numbers.items()))
    print(next(late), list(late))
    empty: dict[int, float] = {}
    print(list(reversed(empty.items())), next(reversed(empty.values()), 1.5))
    large = {2**70: "x", 2**71: "y"}
    print(list(reversed(large.items())), list(reversed({1.5: True, 2.5: False}.items())))


def pairs(items: Iterable[tuple[str, int]]) -> str:
    return " ".join(f"{key}={number}" for key, number in items)


def entries(numbers: Mapping[str, int]) -> Iterator[tuple[str, int]]:
    yield from reversed(numbers.items())


def values(numbers: dict[str, int]) -> Iterator[int]:
    return reversed(numbers.values())


def kept() -> None:
    numbers = {"a": 1, "b": 2, "c": 3}
    turned = reversed(numbers.items())
    print(next(turned), list(turned), next(turned, None))
    view = numbers.items()
    numbers["d"] = 4
    print(list(reversed(view)), pairs(reversed(view)), pairs(reversed(numbers.items())))
    print(pairs(entries(numbers)), list(values(numbers)))
    print(Holder(numbers).last(), Holder(make(3)).last(), Holder({"a": [1.5]}).last())


def anything(numbers: Any) -> None:
    print(list(reversed(numbers.items())), next(reversed(numbers.keys())), list(reversed(numbers.values())))


def others() -> None:
    counted = Counter("abca")
    for key, number in reversed(counted.items()):
        print(key, number)
    print(list(reversed(counted.items())), list(reversed(counted.keys())), list(reversed(counted.values())))
    ordered = OrderedDict([("x", 1), ("y", 2), ("z", 3)])
    ordered.move_to_end("x")
    print(list(reversed(ordered.items())), list(reversed(ordered.keys())), list(reversed(ordered.values())))
    groups: defaultdict[str, list[int]] = defaultdict(list)
    groups["q"].append(1)
    groups["r"].append(2)
    print(list(reversed(groups.items())), list(reversed(groups.keys())), list(reversed(groups.values())))
    prices = Prices(tea=2, cake=5)
    print(list(reversed(prices.items())), list(reversed(prices.keys())), list(reversed(prices.values())))
    frozen = frozendict(a=1, b=2)
    print(list(reversed(frozen.items())), list(reversed(frozen.keys())), list(reversed(frozen.values())))
    shown = MappingProxyType({"a": 1, "b": 2})
    print(list(reversed(shown.items())), list(reversed(shown.keys())), list(reversed(shown.values())))
    film: Film = {"name": "Metropolis", "year": 1927}
    print(list(reversed(film.items())), list(reversed(film.keys())), list(reversed(film.values())))


loops()
calls()
kept()
anything(json.loads('{"a": 1, "b": [2], "c": null}'))
others()
