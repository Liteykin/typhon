"""Objects without a hash as keys, without an order in `sorted`, and wrong operators."""

from dataclasses import dataclass


class NoHash:
    def __init__(self, n: int) -> None:
        self.n = n

    def __eq__(self, other: object) -> bool:
        return isinstance(other, NoHash) and self.n == other.n


@dataclass
class Open:
    n: int


@dataclass(frozen=True)
class Holds:
    items: list[int]


@dataclass(frozen=True)
class HoldsNoHash:
    item: NoHash


class Changes:
    def __init__(self, log: "list[Changes]") -> None:
        self.log = log
        self.count = 0

    def __repr__(self) -> str:
        self.count += 1
        self.log.append(self)
        return "x"


class NoOrder:
    def __init__(self, n: int) -> None:
        self.n = n


@dataclass
class DataNoOrder:
    n: int


a = {NoHash(1): 1}
b = {Open(1)}
c = {Holds([1])}
d = {HoldsNoHash(NoHash(1))}
e = hash(NoHash(1))
f = hash([1])
g = {(1, Open(2)): 3}
print([Changes([])])
print(sorted([NoOrder(1)]), max(NoOrder(1), NoOrder(2)))
print(DataNoOrder(1) < DataNoOrder(2))
print([NoOrder(1)])
print({"a": NoOrder(1)})
