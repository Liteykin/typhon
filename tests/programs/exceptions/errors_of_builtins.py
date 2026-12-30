"""The texts of all exceptions from operators, functions and methods. A script wrote this."""

import math
from dataclasses import dataclass


@dataclass
class Box:
    v: int
    s: str

    def get(self, k: int) -> str:
        return self.s[k]


def show(e: Exception) -> None:
    print(" ", repr(e), "|", e, "|", type(e).__name__)


def c0_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(int(s0))
    except Exception as e:
        show(e)


def c1_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(int("12x" + s1))
    except Exception as e:
        show(e)


def c2_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(float(s1 + "q"))
    except Exception as e:
        show(e)


def c3_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(xs[n9])
    except Exception as e:
        show(e)


def c4_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(xs[-n9])
    except Exception as e:
        show(e)


def c5_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(xs.pop(n9))
    except Exception as e:
        show(e)


def c6_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(xs.index(n9))
    except Exception as e:
        show(e)


def c7_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(xs.remove(n9))
    except Exception as e:
        show(e)


def c8_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(ls.pop())
    except Exception as e:
        show(e)


def c9_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(min(ls))
    except Exception as e:
        show(e)


def c10_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(max(ls))
    except Exception as e:
        show(e)


def c11_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(d["q" + s1])
    except Exception as e:
        show(e)


def c12_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(d.pop("zz" + s1))
    except Exception as e:
        show(e)


def c13_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(de.popitem())
    except Exception as e:
        show(e)


def c14_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(st.remove(n9))
    except Exception as e:
        show(e)


def c15_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(se.pop())
    except Exception as e:
        show(e)


def c16_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1[n9])
    except Exception as e:
        show(e)


def c17_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1.split(s0))
    except Exception as e:
        show(e)


def c18_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1.rsplit(s0))
    except Exception as e:
        show(e)


def c19_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1.partition(s0))
    except Exception as e:
        show(e)


def c20_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1.rpartition(s0))
    except Exception as e:
        show(e)


def c21_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1.center(9, s1))
    except Exception as e:
        show(e)


def c22_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1.ljust(9, s1))
    except Exception as e:
        show(e)


def c23_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1.index("zz"))
    except Exception as e:
        show(e)


def c24_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1.rindex("zz"))
    except Exception as e:
        show(e)


def c25_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1.replace(s0, "-", n9))
    except Exception as e:
        show(e)


def c26_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1 * n9)
    except Exception as e:
        show(e)


def c27_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(ord(s1))
    except Exception as e:
        show(e)


def c28_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(ord(s0))
    except Exception as e:
        show(e)


def c29_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(chr(-n9))
    except Exception as e:
        show(e)


def c30_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(chr(n9 * 1000000))
    except Exception as e:
        show(e)


def c31_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(n9 // z)
    except Exception as e:
        show(e)


def c32_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(n9 % z)
    except Exception as e:
        show(e)


def c33_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(n9 / z)
    except Exception as e:
        show(e)


def c34_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(f1 / z)
    except Exception as e:
        show(e)


def c35_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(f1 // fz)
    except Exception as e:
        show(e)


def c36_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(f1 % fz)
    except Exception as e:
        show(e)


def c37_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(z ** -1)
    except Exception as e:
        show(e)


def c38_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(fz ** -1.0)
    except Exception as e:
        show(e)


def c39_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(n9 << -n9)
    except Exception as e:
        show(e)


def c40_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(n9 >> -n9)
    except Exception as e:
        show(e)


def c41_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(int(inf))
    except Exception as e:
        show(e)


def c42_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(int(nan))
    except Exception as e:
        show(e)


def c43_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(round(inf))
    except Exception as e:
        show(e)


def c44_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(round(nan))
    except Exception as e:
        show(e)


def c45_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(f1 ** 1e10 if f1 > 100.0 else (f1 * 1e200) ** 2.0)
    except Exception as e:
        show(e)


def c46_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(math.sqrt(-f1))
    except Exception as e:
        show(e)


def c47_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(xs[::z])
    except Exception as e:
        show(e)


def c48_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1[::z])
    except Exception as e:
        show(e)


def c49_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(int(s1, 10))
    except Exception as e:
        show(e)


def c50_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(int("zz", 16))
    except Exception as e:
        show(e)


def c51_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(int("10", 99))
    except Exception as e:
        show(e)


def c52_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(big / n9)
    except Exception as e:
        show(e)


def c53_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(float(big ** 40))
    except Exception as e:
        show(e)


def c54_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(n9 / big ** 40)
    except Exception as e:
        show(e)


def c55_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1 + s1[n9:])
    except Exception as e:
        show(e)


def c56_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(f"{f1:.3f}" + s1[n9])
    except Exception as e:
        show(e)


def c57_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(f"{n9:c}")
    except Exception as e:
        show(e)


def c58_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(f"{big:c}")
    except Exception as e:
        show(e)


def c59_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(sorted(xs)[n9])
    except Exception as e:
        show(e)


def c60_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print([x // z for x in xs])
    except Exception as e:
        show(e)


def c61_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print({x: 1 // z for x in xs})
    except Exception as e:
        show(e)


def c62_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print({x // z for x in xs})
    except Exception as e:
        show(e)


def c63_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(sum(x // z for x in xs))
    except Exception as e:
        show(e)


def c64_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print([int(q) for q in s1])
    except Exception as e:
        show(e)


def c65_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print([s1[k] for k in range(5)])
    except Exception as e:
        show(e)


def c66_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(any(x // z > 1 for x in xs))
    except Exception as e:
        show(e)


def c67_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(list(range(n9))[n9])
    except Exception as e:
        show(e)


def c68_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(opt.v if opt is not None else xs[n9])
    except Exception as e:
        show(e)


def c69_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1.join([s1, s1[n9]]))
    except Exception as e:
        show(e)


def c70_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1, xs[n9])
    except Exception as e:
        show(e)


def c71_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1, end=s1[n9])
    except Exception as e:
        show(e)


def c72_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(dl["b" + s1])
    except Exception as e:
        show(e)


def c73_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(dl["a"].pop(n9))
    except Exception as e:
        show(e)


def c74_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(dl["a"][n9])
    except Exception as e:
        show(e)


def c75_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(len(dl["qq" + s1]))
    except Exception as e:
        show(e)


def c76_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(s1.startswith(s1[n9]))
    except Exception as e:
        show(e)


def c77_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(bool(xs[n9]))
    except Exception as e:
        show(e)


def c78_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(abs(xs[n9]))
    except Exception as e:
        show(e)


def c79_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print((1, xs[n9], s1))
    except Exception as e:
        show(e)


def c80_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print([xs, [xs[n9]]])
    except Exception as e:
        show(e)


def c81_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print({"a" + s1: xs, "b": [xs[n9]]})
    except Exception as e:
        show(e)


def c82_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(Box(xs[n9], s1))
    except Exception as e:
        show(e)


def c83_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(Box(1, s1[n9]))
    except Exception as e:
        show(e)


def c84_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print([Box(1, s1), Box(2, s1[n9])])
    except Exception as e:
        show(e)


def c85_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print([Box(k, s1[k]) for k in range(9)])
    except Exception as e:
        show(e)


def c86_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(Box(1, s1).get(n9))
    except Exception as e:
        show(e)


def c87_0(n9: int, z: int, f1: float, fz: float, inf: float, nan: float, s0: str, s1: str, xs: list[int], ls: list[int], d: dict[str, int], de: dict[str, int], dl: dict[str, list[int]], st: set[int], se: set[int], big: int, opt: Box | None) -> None:
    try:
        print(input())
    except Exception as e:
        show(e)


def main() -> None:
    try:
        c0_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('0', end='')
        show(e)
    try:
        c1_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('1', end='')
        show(e)
    try:
        c2_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('2', end='')
        show(e)
    try:
        c3_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('3', end='')
        show(e)
    try:
        c4_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('4', end='')
        show(e)
    try:
        c5_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('5', end='')
        show(e)
    try:
        c6_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('6', end='')
        show(e)
    try:
        c7_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('7', end='')
        show(e)
    try:
        c8_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('8', end='')
        show(e)
    try:
        c9_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('9', end='')
        show(e)
    try:
        c10_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('10', end='')
        show(e)
    try:
        c11_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('11', end='')
        show(e)
    try:
        c12_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('12', end='')
        show(e)
    try:
        c13_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('13', end='')
        show(e)
    try:
        c14_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('14', end='')
        show(e)
    try:
        c15_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('15', end='')
        show(e)
    try:
        c16_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('16', end='')
        show(e)
    try:
        c17_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('17', end='')
        show(e)
    try:
        c18_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('18', end='')
        show(e)
    try:
        c19_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('19', end='')
        show(e)
    try:
        c20_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('20', end='')
        show(e)
    try:
        c21_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('21', end='')
        show(e)
    try:
        c22_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('22', end='')
        show(e)
    try:
        c23_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('23', end='')
        show(e)
    try:
        c24_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('24', end='')
        show(e)
    try:
        c25_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('25', end='')
        show(e)
    try:
        c26_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('26', end='')
        show(e)
    try:
        c27_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('27', end='')
        show(e)
    try:
        c28_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('28', end='')
        show(e)
    try:
        c29_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('29', end='')
        show(e)
    try:
        c30_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('30', end='')
        show(e)
    try:
        c31_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('31', end='')
        show(e)
    try:
        c32_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('32', end='')
        show(e)
    try:
        c33_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('33', end='')
        show(e)
    try:
        c34_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('34', end='')
        show(e)
    try:
        c35_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('35', end='')
        show(e)
    try:
        c36_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('36', end='')
        show(e)
    try:
        c37_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('37', end='')
        show(e)
    try:
        c38_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('38', end='')
        show(e)
    try:
        c39_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('39', end='')
        show(e)
    try:
        c40_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('40', end='')
        show(e)
    try:
        c41_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('41', end='')
        show(e)
    try:
        c42_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('42', end='')
        show(e)
    try:
        c43_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('43', end='')
        show(e)
    try:
        c44_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('44', end='')
        show(e)
    try:
        c45_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('45', end='')
        show(e)
    try:
        c46_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('46', end='')
        show(e)
    try:
        c47_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('47', end='')
        show(e)
    try:
        c48_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('48', end='')
        show(e)
    try:
        c49_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('49', end='')
        show(e)
    try:
        c50_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('50', end='')
        show(e)
    try:
        c51_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('51', end='')
        show(e)
    try:
        c52_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('52', end='')
        show(e)
    try:
        c53_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('53', end='')
        show(e)
    try:
        c54_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('54', end='')
        show(e)
    try:
        c55_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('55', end='')
        show(e)
    try:
        c56_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('56', end='')
        show(e)
    try:
        c57_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('57', end='')
        show(e)
    try:
        c58_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('58', end='')
        show(e)
    try:
        c59_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('59', end='')
        show(e)
    try:
        c60_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('60', end='')
        show(e)
    try:
        c61_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('61', end='')
        show(e)
    try:
        c62_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('62', end='')
        show(e)
    try:
        c63_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('63', end='')
        show(e)
    try:
        c64_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('64', end='')
        show(e)
    try:
        c65_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('65', end='')
        show(e)
    try:
        c66_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('66', end='')
        show(e)
    try:
        c67_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('67', end='')
        show(e)
    try:
        c68_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('68', end='')
        show(e)
    try:
        c69_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('69', end='')
        show(e)
    try:
        c70_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('70', end='')
        show(e)
    try:
        c71_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('71', end='')
        show(e)
    try:
        c72_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('72', end='')
        show(e)
    try:
        c73_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('73', end='')
        show(e)
    try:
        c74_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('74', end='')
        show(e)
    try:
        c75_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('75', end='')
        show(e)
    try:
        c76_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('76', end='')
        show(e)
    try:
        c77_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('77', end='')
        show(e)
    try:
        c78_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('78', end='')
        show(e)
    try:
        c79_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('79', end='')
        show(e)
    try:
        c80_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('80', end='')
        show(e)
    try:
        c81_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('81', end='')
        show(e)
    try:
        c82_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('82', end='')
        show(e)
    try:
        c83_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('83', end='')
        show(e)
    try:
        c84_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('84', end='')
        show(e)
    try:
        c85_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('85', end='')
        show(e)
    try:
        c86_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('86', end='')
        show(e)
    try:
        c87_0(9, 0, 1.5, 0.0, float("inf"), float("nan"), "", "ab", [3, 1, 2], [], {"a": 1}, {}, {"a": [1, 2]}, {1, 2}, set(), 10 ** 30, None)
    except Exception as e:
        print('87', end='')
        show(e)


main()


def shift_back() -> int:
    try:
        return 4 << -1
    except ValueError as error:
        print("caught", error)
    try:
        return 4 >> -2
    except ValueError as error:
        print("caught", error)
    return 0


print(shift_back())
