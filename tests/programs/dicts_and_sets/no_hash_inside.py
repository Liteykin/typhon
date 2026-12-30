"""The same for keys inside of others, and in other tables."""

import sys
from collections import defaultdict
from dataclasses import dataclass


class C:
    def __init__(self, x: int) -> None:
        self.x = x

    def __repr__(self) -> str:
        return "C"


class D(C):
    __hash__ = None


class Row(C):
    def __hash__(self) -> int:
        raise TypeError


class Loud(C):
    def __hash__(self) -> int:
        raise TypeError("a", self.x)


@dataclass(frozen=True)
class Box:
    inner: C


class Cache(dict[C, int]):
    pass


def attempt(x: C, go: int) -> object:
    if go == 0:
        return {Box(x): 1}
    if go == 1:
        return {(1, (x, 2))}
    if go == 2:
        d: defaultdict[C, int] = defaultdict(int)
        d[x] += 1
        return d
    if go == 3:
        c = Cache()
        c[x] = 1
        return c
    if go == 4:
        return {x} | {x}
    if go == 5:
        return {x}.issubset([x])
    if go == 6:
        return {C(1)}.isdisjoint([x])
    if go == 7:
        return hash(Box(x)) != 0
    if go == 8:
        return {C(1)} - {x}
    if go == 9:
        return {C(1)} == {x}
    return None


for x in [D(len(sys.argv)), Row(1), Loud(1)]:
    for go in range(10):
        try:
            print(go, attempt(x, go))
        except TypeError as error:
            print(go, error, len(error.args), error.__cause__, error.__context__)
