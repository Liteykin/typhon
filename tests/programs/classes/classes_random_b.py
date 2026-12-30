"""More classes below each other, written by `tests/fuzz/fuzz.py --objects`."""

from __future__ import annotations
from dataclasses import dataclass, field
from abc import ABC, abstractmethod
from typing import Optional, List


class C0:
    K = 6
    S = 'a'

    def __init__(self, p0: list[int]) -> None:
        self.f0: list[int] = p0
        print('init', self.show(1))

    def calc(self, k: int = 4) -> int:
        return self.K + C0.K + self.K

    def show(self, k: int) -> str:
        return f'C0:{k}{self.f0}{self.S}'

    @property
    def prop(self) -> int:
        return self.K

    def kids(self) -> list[C0]:
        out: list[C0] = []
        return out


class C1(C0):
    def __init__(self, p0: int, p1: dict[str, int], p2: list[int]) -> None:
        self.f1 = p0
        self.f2: dict[str, int] = p1
        self.f3: list[int] = p2 + p2
        super().__init__(p2)
        self.f0 = p2
        print('init', self.show(1))

    def calc(self, k: int = 1) -> int:
        return len(self.f3) + k - super().calc(k)


class C2(C0):
    def __init__(self, p0: bool, b0: list[int]) -> None:
        self.f4: bool = p0
        super().__init__(b0)
        self.f0 = []

    def show(self, k: int) -> str:
        return f'C2:{k}{self.f4}{self.f0}{self.S}' + super().show(k + 1)

    def kids(self) -> list[C0]:
        out: list[C0] = []
        return out


class C3(C2):
    K = 8

    def __init__(self, p0: list[str], p1: str, p2: dict[str, int], b0: bool) -> None:
        self.f5: list[str] = p0 + p0
        self.f6: str = p1
        self.f7: dict[str, int] = p2
        super().__init__(b0, [-4])
        print('init', self.show(1))


class C4(C0):
    K = 1
    S = 'é'

    def __init__(self, p0: bool, p1: int, p2: Optional[C0]) -> None:
        self.f8 = p0
        self.f9: int = p1 * 2
        self.f10: Optional[C0] = p2
        super().__init__([25])
        print('init', self.show(1))

    def calc(self, k: int = 3) -> int:
        return 1 + self.f9 - super().calc()


class C5(C4):
    def __init__(self, p0: bool, p1: list[C0], p2: tuple[int, str], b0: bool, b1: int, b2: Optional[C0]) -> None:
        self.f11 = p0
        self.f12: list[C0] = p1
        self.f13: tuple[int, str] = p2
        super().__init__(b0, b1, b2)
        self.f8 = False

    def show(self, k: int) -> str:
        return f'C5:{k}{self.f11}{len(self.f12)}{self.S}'

    @property
    def prop(self) -> int:
        return len(self.f12)


class C6(C4):
    S = 'é'

    def __init__(self, p0: str, p1: int, p2: list[C0], b0: bool) -> None:
        self.f14 = p0
        self.f15: int = p1 * 2
        self.f16: list[C0] = p2
        super().__init__(b0, p1, None)
        self.f8 = False
        print('init', self.show(1))

    def calc(self, k: int = 2) -> int:
        return len(self.f14) + len(self.f0) + self.f9 - super().calc(k)

    @property
    def prop(self) -> int:
        return self.f15

    def kids(self) -> list[C0]:
        out: list[C0] = []
        out += self.f16
        if self.f10 is not None:
            out.append(self.f10)
        return out


def walk(all: list[C0], deep: int) -> int:
    total = 0
    for c in all:
        total += c.calc() + c.calc(2) + c.prop
        print(' ' * deep + c.show(deep), c.K, c.S)
        if isinstance(c, C5):
            print('is C5', c.f11, c.f13)
        elif isinstance(c, C4):
            print('is C4', c.f8, c.f9)
            c.f9 += 1
        elif isinstance(c, C3):
            print('is C3', c.f6, c.f7)
        if deep < 3:
            total += walk(c.kids(), deep + 1)
    return total % 1000003


def main() -> None:
    v0 = C5(False, [C4(False, 15, None)], (6, 'bc'), False, 37, C3(['é', 'bc'], 'x y', {'a': 35}, False))
    v1: C0 = C5(True, [C0([16, 8]), C0([16])], (14, 'bc'), False, 34, None)
    v2 = C6('é', 18, [C6('é', 32, [], False)], True)
    v3 = C0([9, 40])
    all: list[C0] = [v0, v1, v2, v3, C6('bc', 37, [C1(39, {}, [21]), C4(False, 26, None)], True)]
    print(walk(all, 0))
    all.append(all[0])
    print(walk(all[1:], 2))
    print([isinstance(c, C3) for c in all], [c.prop for c in all])


main()
print(C0.K)

