"""A list or a dictionary that is written into an `Any` can take anything later, whatever else is in an `Any`."""

from typing import Any


class Box:
    def __init__(self) -> None:
        self.data: Any = None


# These are what a new list or dictionary could be taken for.
numbers: list[int] = [1, 2]
halves: list[float] = [1.5]
pairs: list[tuple[int, int]] = [(1, 2)]
ages: dict[str, int] = {"a": 1}
kept: list[Any] = [numbers, halves, pairs, ages]
total: Any = 0


def lists() -> None:
    items: Any = [1, 2]
    print(sum(items), max(items), len(items), items[1] + 1)
    items[0] = 5
    items.append("text")
    for item in items:
        print(item)
    later: Any = None
    later = [1]
    later[0] = 2.5
    empty: Any = []
    empty.append(7)
    empty[0] = 8
    halves_too: Any = [1.5]
    halves_too.append(1)
    print(later, empty, halves_too)


def dictionaries() -> None:
    table: Any = {"b": 1}
    table["a"] = 7
    table["b"] += 5
    print(table, table.get("c", 3))
    copied: Any = {}
    for key, value in table.items():
        copied[key] = value
    made: Any = dict()
    made["x"] = None
    print(copied, made)


def other_ways(test: bool) -> None:
    doubled: Any = [x * 2 for x in numbers]
    doubled[0] = "first"
    counted: Any = {str(x): x for x in numbers}
    counted["3"] = 3.5
    spread: Any = [*numbers, 3]
    spread[0] = 9
    either: Any = [1] if test else [2]
    either[0] = 9
    print(doubled, counted, spread, either)
    chosen: list[int] | str = numbers if test else []
    chosen.append(3)
    print(chosen)
    if walrus := [1]:
        walrus[0] = 4
    first: Any = 0
    second: Any = 0
    first, second = [1], {"a": 1}
    first[0] = 9
    second["b"] = 2
    first, second = second, first
    first["c"] = 3
    second.append("x")
    print(walrus, first, second)
    box = Box()
    box.data = [1]
    box.data[0] = 6
    row: dict[str, Any] = {}
    row["x"] = [1]
    row["x"][0] = 9
    print(box.data, row)


def outside() -> None:
    global total
    total = [1]
    total[0] = 2
    total.append("a")


lists()
dictionaries()
other_ways(True)
outside()
print(total, kept)
