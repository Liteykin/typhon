"""What `keys()`, `items()` and `values()` give, for an own `Mapping` and kept from a dictionary."""

from collections.abc import ItemsView, Iterator, KeysView, Mapping, MappingView, MutableSet, Set, ValuesView


class Low(Mapping[str, int]):
    def __init__(self, **data: int) -> None:
        self.data = data

    def __getitem__(self, key: str) -> int:
        return self.data[key]

    def __iter__(self) -> Iterator[str]:
        return iter(self.data)

    def __len__(self) -> int:
        return len(self.data)

    def __repr__(self) -> str:
        return f"Low({self.data})"


m, n = Low(a=1, b=2), Low(b=2, c=3)
print(m.keys(), m.items(), m.values(), len(m.keys()), len(m.values()))
print(sorted(m.keys() & n.keys()), sorted(m.keys() | {"z"}), m.keys() - {"a"}, sorted(m.keys() ^ n.keys()), {"a", "q"} & m.keys())
print(sorted(m.items() & n.items()), m.items() - n.items(), sorted({("z", 1)} | m.items()))
print(m.keys() == {"a", "b"}, m.keys() == n.keys(), m.keys() <= {"a", "b", "c"}, m.keys() < {"a", "b"}, m.keys() >= Low(a=5).keys())
print(m.keys().isdisjoint(n.keys()), m.items().isdisjoint([("a", 2)]), ("a", 1) in m.items(), ("a", 2) in m.items(), 2 in m.values())


class Store:
    def __init__(self) -> None:
        self.data = {"x": 1, "y": 2}
        self.low = Low(p=4)

    def keys(self) -> KeysView[str]:
        return self.data.keys()

    def values(self) -> ValuesView[int]:
        return self.data.values()

    def items(self) -> ItemsView[str, int]:
        return self.data.items()

    def low_keys(self, own: bool) -> KeysView[str]:
        return self.low.keys() if own else self.data.keys()


s = Store()
keys = s.keys()
s.data["z"] = 3
print(keys, list(s.values()), len(s.items()), "z" in keys, sorted(keys & {"x", "z"}), [k + str(v) for k, v in s.items()])
print(s.low_keys(True), s.low_keys(False), sorted(s.low_keys(False) - {"x"}))


def tell(x: object) -> None:
    print(isinstance(x, MappingView), isinstance(x, KeysView), isinstance(x, ItemsView), isinstance(x, ValuesView), isinstance(x, Set))


tell(m.keys())
tell(s.keys())
tell(s.items())
tell(m.values())
tell({"a"})
tell(1)


class Small(Set[int]):
    def __init__(self, items: list[int]) -> None:
        self.items = items

    def __contains__(self, item: object) -> bool:
        return item in self.items

    def __iter__(self) -> Iterator[int]:
        return iter(self.items)

    def __len__(self) -> int:
        return len(self.items)


class Changing(MutableSet[int]):
    def __init__(self, items: list[int]) -> None:
        self.items = items

    def __contains__(self, item: object) -> bool:
        return item in self.items

    def __iter__(self) -> Iterator[int]:
        return iter(self.items)

    def __len__(self) -> int:
        return len(self.items)

    def add(self, value: int) -> None:
        if value not in self.items:
            self.items.append(value)

    def discard(self, value: int) -> None:
        if value in self.items:
            self.items.remove(value)


class Table(Mapping[str, int]):
    def __getitem__(self, key: str) -> int:
        return {"a": 1, "b": 2}[key]

    def __iter__(self) -> Iterator[str]:
        return iter("ab")

    def __len__(self) -> int:
        return 2

    def __repr__(self) -> str:
        return "Table()"


def smaller_and_larger() -> None:
    print(
        Small([1, 2]) <= Small([2, 3, 4]), Small([1, 2]) < Small([1, 2, 3]), Small([1, 2]) >= Small([2]),
        Small([1, 2]) >= Small([3]),
    )
    some = Changing([1, 2, 3])
    some ^= Changing([3, 4])
    print(some.items)
    some ^= Changing([1, 5])
    print(sorted(some.items))
    keys = Table().keys()
    print("a" in keys, "c" in keys, isinstance(keys, KeysView), len(keys))


smaller_and_larger()
