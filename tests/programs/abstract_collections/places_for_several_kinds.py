"""A `Mapping` can be a dictionary or an own object, a `Sequence` also a text, a tuple or a `range`."""

from abc import ABC, abstractmethod
from collections import deque
from collections.abc import (
    Collection,
    Iterable,
    Iterator,
    Mapping,
    MutableMapping,
    MutableSequence,
    Sequence,
    Set,
)


class Lower(MutableMapping[str, int]):
    def __init__(self) -> None:
        self.data: dict[str, int] = {}

    def __getitem__(self, key: str) -> int:
        return self.data[key.lower()]

    def __setitem__(self, key: str, value: int) -> None:
        self.data[key.lower()] = value

    def __delitem__(self, key: str) -> None:
        del self.data[key.lower()]

    def __iter__(self) -> Iterator[str]:
        return iter(self.data)

    def __len__(self) -> int:
        return len(self.data)


def fill(store: MutableMapping[str, int]) -> MutableMapping[str, int]:
    store["A"] = 1
    store["b"] = store.get("a", 0) + 5
    store.setdefault("c", 7)
    store.update({"d": 8})
    del store["b"]
    return store


for store in (fill({}), fill(Lower())):
    print(dict(store), len(store), sorted(store), store.pop("c"), "A" in store, store.pop("zz", -1))


def pick(row: Sequence[str], at: int = 0) -> str:
    return row[at]


print(pick("abc", 1), pick(["x", "y"], 1), pick(("p", "q"), 1), pick(deque(["d", "e"]), 1))


class Page:
    def __init__(self, lines: Iterable[str], tags: Collection[str] = (), names: Set[str] = frozenset()) -> None:
        self.lines = lines
        self.tags = tags
        self.names = names

    def show(self) -> None:
        print([line.upper() for line in self.lines], len(self.tags), "a" in self.tags, sorted(self.names))


Page(["one", "two"]).show()
Page(("three",), ["a"], {"n"}).show()
Page({"four"}, {"a", "b"}, frozenset({"m"})).show()
Page("five", "abc").show()


def add(items: MutableSequence[int], value: int) -> None:
    items.append(value)
    items.insert(0, value)
    items[1] += 1


xs = [1, 2]
add(xs, 5)
ys = deque([3])
add(ys, 6)
print(xs, ys)


def both(first: Sequence[int], second: Sequence[int] | None = None) -> Sequence[int]:
    if second is None:
        return first
    return second


print(both([1]), both([1], (2, 3)), both((4,))[0], len(both(range(5))))
