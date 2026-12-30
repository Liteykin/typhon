"""What `isinstance` and `match` say about `Mapping`, `Sequence` and the others."""

import collections.abc
from collections import deque
from collections.abc import Callable, Collection, Container, Hashable, Iterable, Iterator, Mapping, MutableMapping, MutableSequence, Sequence, Set, Sized
from typing import Any


class Env(Mapping[str, str]):
    def __init__(self, **values: str) -> None:
        self.values_ = values

    def __getitem__(self, key: str) -> str:
        return self.values_[key]

    def __iter__(self) -> Iterator[str]:
        yield from self.values_

    def __len__(self) -> int:
        return len(self.values_)


class Plain:
    pass


class Ring:
    def __iter__(self) -> Iterator[int]:
        yield 1

    def __call__(self) -> int:
        return 5


def kinds(x: Any) -> str:
    found: list[str] = []
    if isinstance(x, Mapping):
        found.append("Mapping")
    if isinstance(x, MutableMapping):
        found.append("MutableMapping")
    if isinstance(x, Sequence):
        found.append("Sequence")
    if isinstance(x, MutableSequence):
        found.append("MutableSequence")
    if isinstance(x, Set):
        found.append("Set")
    if isinstance(x, Iterable):
        found.append("Iterable")
    if isinstance(x, Collection):
        found.append("Collection")
    if isinstance(x, Iterator):
        found.append("Iterator")
    if isinstance(x, Sized):
        found.append("Sized")
    if isinstance(x, Container):
        found.append("Container")
    if isinstance(x, Hashable):
        found.append("Hashable")
    if isinstance(x, Callable):
        found.append("Callable")
    if isinstance(x, (Set, collections.abc.Mapping)):
        found.append("both")
    return " ".join(found)


values: list[Any] = [
    1, 1.5, "a", None, True, [1], (1, 2), {1}, {"a": 1}, b"x", bytearray(b"y"), Env(a="b"), Plain(), Ring(), range(3),
    deque([1]), frozenset([2]),
]
for value in values:
    print(type(value).__name__, "->", kinds(value))


def flat(x: int | Sequence[int] | Mapping[str, int]) -> list[int]:
    if isinstance(x, Mapping):
        return list(x.values())
    if isinstance(x, Sequence):
        return list(x)
    return [x]


print(flat(1), flat([1, 2]), flat((3,)), flat({"a": 5}))


def show(x: object) -> str:
    match x:
        case str():
            return "text"
        case Mapping():
            return "mapping"
        case Sequence():
            return "sequence"
        case _:
            return "other"


print(show("a"), show({"a": 1}), show([1]), show(2.5), show(Env()))
