"""dict(x) and d.update(x) for objects that have keys and values, but are no dictionaries."""

from collections import UserDict
from typing import Iterator


class Settings:
    def __init__(self, **values: int) -> None:
        self.values = values

    def keys(self) -> Iterator[str]:
        print("keys")
        yield from self.values

    def __getitem__(self, name: str) -> int:
        print("get", name)
        return self.values[name] * 10


class Squares[K]:
    def __init__(self, names: list[K]) -> None:
        self.names = names

    def keys(self) -> Iterator[K]:
        yield from self.names

    def __getitem__(self, name: K) -> int:
        return self.names.index(name) ** 2


print(dict(Settings(a=1, b=2)))
print(dict(Settings()))
known = {"x": 5, "b": 0}
known.update(Settings(b=3, c=4))
print(known)
known.update(UserDict({"d": 1, "x": 6}))
print(known, dict(UserDict({1.5: "a"})))
print(dict(Squares(["p", "q", "r"])), dict(Squares([3, 2, 1])))
copied = dict(Squares([(1, 2), (3, 4)]))
copied[5, 6] = 7
print(copied)
