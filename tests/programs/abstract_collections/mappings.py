"""Classes based on `Mapping` and `MutableMapping` get the other methods from there."""

from collections.abc import Iterator, Mapping, MutableMapping


class Settings(Mapping[str, int]):
    def __init__(self, data: dict[str, int]) -> None:
        self._data = data

    def __getitem__(self, key: str) -> int:
        return self._data[key]

    def __iter__(self) -> Iterator[str]:
        return iter(self._data)

    def __len__(self) -> int:
        return len(self._data)


s = Settings({"a": 1, "b": 2})
print(s["a"], len(s), list(s), "a" in s, s.get("c"), s.get("a", 5), list(s.items()), dict(s), s == {"a": 1, "b": 2})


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


m = Lower()
m["A"] = 1
m.update({"B": 2})
print(m.pop("a"), m.setdefault("c", 7), dict(m), m.pop("zz", 0))
print(m.popitem(), len(m), sorted(m.keys()), sorted(m.values()), "C" in m, m != {"c": 7})
m.clear()
try:
    m.popitem()
except KeyError as error:
    print(repr(error))
print(len(m), m.get("a"), list(m.items()))
