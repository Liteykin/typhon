"""A data class that nobody changes, inside of a type that has it inside again."""

import copy
from dataclasses import dataclass


@dataclass(frozen=True)
class Named:
    name: str
    value: "Value"


type Value = int | tuple[Named, Value]


def pick(n: int) -> Value:
    return 1 if n == 0 else (Named("a", 1), (Named("b", pick(n - 1)), 3))


def wider(value: Value | str) -> bool:
    return value == pick(1)


all = [pick(0), pick(1), pick(2)]
for one in all:
    other: object = one
    print([one == two for two in all], [other == two for two in all], one in all[1:], all.index(one), wider(one))
    print(hash(one) == hash(copy.deepcopy(one)), copy.deepcopy(one) == one, one)
print(len({*all, pick(1), pick(2)}), {one: n for n, one in enumerate(all)}[pick(2)], wider("a"))
