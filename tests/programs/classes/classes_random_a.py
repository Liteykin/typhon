"""Classes below each other, written by `tests/fuzz/fuzz.py --objects`."""

from __future__ import annotations
from dataclasses import dataclass, field
from abc import ABC, abstractmethod
from typing import Optional, List


class C0:
    K = 7
    S = 'x y'

    def __init__(self) -> None:
        print('init', self.show(1))

    def calc(self, k: int = 3) -> int:
        return k + C0.K

    def show(self, k: int) -> str:
        return f'C0:{k}{self.S}'

    @property
    def prop(self) -> int:
        return C0.K

    def kids(self) -> list[C0]:
        out: list[C0] = []
        return out


class C1(C0):
    S = 'x y'

    def __init__(self, p0: float, p1: float, p2: str) -> None:
        self.f1: float = p0
        self.f2: float = p1
        self.f3 = p2
        super().__init__()


class C2(C0):
    S = 'a'


class C3(C2):
    def __init__(self, p0: list[int]) -> None:
        self.f4: list[int] = p0
        super().__init__()
        print('init', self.show(1))

    def show(self, k: int) -> str:
        return f'C3:{k}{self.f4}{self.S}'

    def kids(self) -> list[C0]:
        out: list[C0] = []
        return out


class C4(C2):
    def __init__(self, p0: int, p1: Optional[C0], p2: list[C0]) -> None:
        self.f5 = p0
        self.f6: Optional[C0] = p1
        self.f7: list[C0] = p2
        super().__init__()

    def show(self, k: int) -> str:
        return f'C4:{k}{self.f6 is None}{len(self.f7)}{self.S}'


class C5(C0):
    K = 7

    def __init__(self, p0: Optional[C0]) -> None:
        self.f8: Optional[C0] = p0
        super().__init__()

    def calc(self, k: int = 1) -> int:
        return 1 + C0.K + k + k

    def show(self, k: int) -> str:
        return f'C5:{k}{self.f8 is None}{self.S}'

    @property
    def prop(self) -> int:
        return 3

    def kids(self) -> list[C0]:
        out: list[C0] = []
        if self.f8 is not None:
            out.append(self.f8)
        return out


def walk(all: list[C0], deep: int) -> int:
    total = 0
    for c in all:
        total += c.calc() + c.calc(2) + c.prop
        print(' ' * deep + c.show(deep), c.K, c.S)
        if isinstance(c, C2):
            print('is C2', 0)
        elif isinstance(c, C1):
            print('is C1', c.f2, c.f3)
        elif isinstance(c, C0):
            print('is C0', 0)
        if deep < 3:
            total += walk(c.kids(), deep + 1)
    return total % 1000003


def main() -> None:
    v0 = C2()
    v1 = C1(-4.5, -7.25, '')
    v2: C0 = C5(C1(-1.0, 7.25, 'x y'))
    v3: C0 = C5(C2())
    v4 = C4(5, C0(), [C4(4, None, [])])
    all: list[C0] = [v0, v1, v2, v3, v4, C5(C1(0.0, 8.5, 'a'))]
    print(walk(all, 0))
    by: dict[str, C0] = {c.show(0): c for c in all}
    for name in by:
        print(name, by[name].calc())
    print(all[0] == all[-1], v4 in all)


main()
print(C0.K)

