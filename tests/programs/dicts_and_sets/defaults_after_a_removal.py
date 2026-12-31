"""`setdefault` gives a new key its default, also after other keys were removed."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Place:
    x: int
    y: int


class Own:
    """Some keys have the same hash."""

    def __init__(self, number: int) -> None:
        self.number = number

    def __hash__(self) -> int:
        return self.number // 2

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Own) and self.number == other.number

    def __repr__(self) -> str:
        return f"Own({self.number})"


type Pairs = dict[tuple[int, int], int]


def pairs(count: int, gone: list[int]) -> None:
    found: Pairs = {(n, n): 1 for n in range(count)}
    for n in gone:
        del found[n, n]
    for n in range(count, count + 4):
        print(found.setdefault((n, n), n), found.setdefault((n, n), -1), len(found), end=" ")
    print(found)


def lists(count: int, gone: list[int]) -> None:
    found: dict[tuple[int, str], list[int]] = {}
    for n in range(count):
        found.setdefault((n, "a"), []).append(n)
    for n in gone:
        print(found.pop((n, "a")), end=" ")
    for n in range(count + 4):
        found.setdefault((n, "a"), []).append(-n)
    print(found)


def places(count: int, gone: list[int]) -> None:
    found: dict[Place, str] = {Place(n, 0): "old" for n in range(count)}
    for n in gone:
        found.pop(Place(n, 0), None)
    for n in range(count, count + 4):
        print(found.setdefault(Place(n, 0), f"new {n}"), end=" ")
    print(found)


def own(count: int, gone: list[int]) -> None:
    found: dict[Own, float] = {Own(n): 0.5 for n in range(count)}
    for n in gone:
        del found[Own(n)]
    for n in range(count, count + 4):
        print(found.setdefault(Own(n), n / 4), end=" ")
    print(found)


def mixed(count: int, gone: list[int]) -> None:
    found: dict[int | str, tuple[int, str]] = {n if n % 2 else str(n): (n, "old") for n in range(count)}
    for n in gone:
        del found[n if n % 2 else str(n)]
    for n in range(count, count + 4):
        print(found.setdefault(n if n % 2 else str(n), (n, "new")), end=" ")
    print(found)


def maybe(count: int, gone: list[int]) -> None:
    found: dict[str | None, int | None] = {str(n) if n else None: n for n in range(count)}
    for n in gone:
        del found[str(n) if n else None]
    print(found.setdefault(None, 100), found.setdefault("none", None), end=" ")
    for n in range(count, count + 4):
        print(found.setdefault(str(n), n), end=" ")
    print(found)


def last_ones(count: int) -> None:
    """`popitem` takes the last key, and what was removed before it."""
    found: Pairs = {(n, n): n for n in range(count)}
    del found[count - 2, count - 2]
    print(found.popitem(), found.popitem(), end=" ")
    for n in range(count, count + 6):
        print(found.setdefault((n, 0), n), end=" ")
    print(found)


def compare(steps: int, keys: int) -> None:
    """Adds and removes keys in an order that looks random. A second dictionary does it without `setdefault`."""
    found: Pairs = {}
    right: Pairs = {}
    number, wrong, added = 1, 0, 0
    for step in range(1, steps):
        number = number * 48271 % 2147483647
        key = number % keys, number // keys % 3
        match number // 1000 % 8:
            case 0 | 1 | 2:
                wrong += found.pop(key, 0) != right.pop(key, 0)
            case 3 if key in right:
                del found[key], right[key]
            case 4 if right:
                wrong += found.popitem() != right.popitem()
            case _:
                if key not in right:
                    right[key] = step
                    added += 1
                wrong += found.setdefault(key, step) != right[key]
        wrong += len(found) != len(right)
    print(added, wrong, list(found.items()) == list(right.items()))


for count in (3, 4, 5, 6, 10, 11, 21):
    for gone in ([count - 2], [0], [1, count - 1], list(range(count - 1)), list(range(count))):
        pairs(count, gone)
        lists(count, gone)
        places(count, gone)
        own(count, gone)
        mixed(count, gone)
        maybe(count, gone)
    last_ones(count)
for keys in (2, 3, 5, 11, 40):
    compare(4000, keys)
