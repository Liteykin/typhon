"""Methods, built-in functions and lambdas as `key=`."""

from collections.abc import Callable
from dataclasses import dataclass


@dataclass
class P:
    name: str
    age: int

    def rank(self) -> int:
        return -self.age


class Sorter:
    def __init__(self, order: list[str]) -> None:
        self.order = order

    def place(self, name: str) -> int:
        return self.order.index(name)

    def sort_all(self, names: list[str]) -> list[str]:
        return sorted(names, key=self.place)


def group(items: list[int], key: Callable[[int], int]) -> dict[int, list[int]]:
    found: dict[int, list[int]] = {}
    for item in items:
        found.setdefault(key(item), []).append(item)
    return found


people = [P("b", 3), P("a", 5), P("c", 1)]
print(sorted(people, key=P.rank)[0], max(people, key=P.rank))
print(sorted(["b", "C", "a"], key=str.lower), sorted(["bb", "a", "ccc"], key=len, reverse=True))
print(Sorter(["x", "z", "y"]).sort_all(["y", "x", "z"]))
order = ["c", "a", "b"]
names = ["a", "b", "c"]
names.sort(key=order.index)
print(names, sorted(names, key=None))
print(group([1, 2, 3, 4, 5], key=lambda v: v % 2), group([1, 2], lambda v: v))
by: Callable[[str], int] = lambda s: len(s)
print(min(["aaa", "b"], key=by), str.upper("abc"), str.join(",", ["a", "b"]), list.count([1, 1], 1))
