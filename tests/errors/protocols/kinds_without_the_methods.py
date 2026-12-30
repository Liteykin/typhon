"""What built-in kinds have of a protocol."""

from typing import Protocol


class Counted(Protocol):
    def __len__(self) -> int: ...


class Places(Protocol):
    def __getitem__(self, place: int) -> int: ...
    def __setitem__(self, place: int, value: int) -> None: ...


class Adding(Protocol):
    def add(self, value: int) -> None: ...


class Finding(Protocol):
    def index(self, value: int) -> int: ...


def count(value: Counted) -> None:
    print(len(value))


def change(value: Places) -> None:
    pass


def add(value: Adding) -> None:
    pass


def find(value: Finding) -> None:
    pass


count([1])
count("a")
count((1, 2))
count({1: 2})
count({1})
count(5)
change(5)
change("a")
change({1})
add(5)
add([1])
find(5)
find({1})
