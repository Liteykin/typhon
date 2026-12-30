"""Complex numbers with infinities, zeros with a sign and `nan`, how they are read, and every way to show them."""

from typing import Callable

INF, NAN = float("inf"), float("nan")
SOME = [
    complex(0.0, 0.0), complex(-0.0, 0.0), complex(0.0, -0.0), complex(1.5, -3.0), complex(-4.0, 2.0), complex(INF, 0.0),
    complex(-INF, 1.0), complex(1.0, INF), complex(INF, -INF), complex(NAN, 0.0), complex(1.0, NAN), complex(INF, NAN),
    complex(NAN, NAN), complex(2.0 ** 1000, 2.0 ** 1000), complex(-(2.0 ** -1000), 2.0 ** -1010),
]
REAL = [0.0, -0.0, 2.0, -INF, NAN, 2.0 ** 1000]


def said(of: Callable[[], object]) -> str:
    try:
        return str(of())
    except (ArithmeticError, ValueError, TypeError) as error:
        return f"{type(error).__name__}: {error}"


print("== with each other")
for a in SOME:
    print(a, abs(a), bool(a), hash(a) if a == a else "", a.conjugate())
    print("  *", *[a * b for b in SOME])
    print("  /", *[said(lambda: a / b) for b in SOME])
    print("  +", *[a + b for b in SOME])
    print("  -", *[a - b for b in SOME])
print("== with floats")
for a in SOME:
    print("  *", *[a * x for x in REAL], *[x * a for x in REAL])
    print("  /", *[said(lambda: a / x) for x in REAL], *[said(lambda: x / a) for x in REAL])
    print("  +", *[a + x for x in REAL], *[x - a for x in REAL], *[a == x for x in REAL], a == 0, a == 1)
print(said(lambda: SOME[3] / 0), said(lambda: 1 / SOME[0]), 2 / SOME[3], SOME[3] / True)

print("== powers")
for a in (SOME[0], SOME[3], SOME[4], complex(0.0, 1.0), complex(1e200, 0.0)):
    print(a, *[said(lambda: a ** b) for b in (0, 1, 2, -1, 3, 7)])
    if a != 1j:
        # What a rounded step gives isn't the same everywhere.
        print("  ", *[said(lambda: f"{a ** b:.6g}") for b in (-3, 60, 101, 0.75, -0.75, 1 + 1j, -2 - 1j)])
print(said(lambda: f"{2 ** SOME[3]:.6g}"), said(lambda: 0 ** SOME[3]), said(lambda: 0.0 ** complex(2.0, 0.0)), said(lambda: f"{complex(-1) ** 0.3:.6g}"))

print("== reading")
for text in (
    "1", "1j", "-1j", "j", "+j", "-J", "1+2j", "1-j", "1+j", " ( 1.5e3-2.5E-1j ) ", "inf", "-infinityj", "nan+nanj", "1e5j", "1e", "1e+j",
    ".5-.5j", "5.+5.j", "1_0+2_0j", "1__0", "_1", "1_j", "", " ", "(", "()", "(1", "1)", "1 + 2j", "1+2", "1+2jj", "j1", "1+-2j", "1+2i",
    "\u0661+\u0662j", "1\u00a0", "\u20ac", ".", "+", "x", "1.5.2j", "infinit", "--1j",
):
    print(ascii(text), said(lambda: complex(text)), end="; ")
print()

print("== showing")
for how in (
    "", "f", ".2f", ".0e", "E", "g", ".3G", "n", ".3", "#", "#.0f", "#.3g", "+", "-", " ", "+.1f", "z.1f", "z", "+z.0f", "30", "<30.1f", ">30.1f",
    "^30.1f", "*^31.1f", "=30", "*=30", "030", "0", ",", "_", ",.2f", "_.6f", ".6_f", ".7,f", ",.6_f", ",_", "_,", ".6,_f", ",n", ".6_n", ".", ".f", "ff", "d", "s",
    "x%", "99999999999999999999", ".5e", "<", "#.0e", "#g", "F", ".1%",
):
    print(ascii(how), *[said(lambda: "[" + format(number, how) + "]") for number in (
        complex(1234567.891, -0.004), complex(0.0, 1.5), complex(-0.0, -0.0), complex(NAN, -INF), complex(3.0, 4e20))], sep=" ")

print("== sums and other ways")
print(sum([1e16 + 1j, 1.0 + 1e16j, -1e16 - 1e16j]), sum([1j, 2 + 1j], 0.5), sum([complex(INF, 1.0), complex(1.0, NAN)]), sum([1j], start=1j))


class Whole:
    def __complex__(self) -> complex:
        return 1 + 2j


class Real:
    def __float__(self) -> float:
        return 2.5


print(complex(Whole()), complex(Real()), complex.from_number(Whole()), complex.from_number(Real()), complex.from_number(3), complex.from_number(1j))
print(complex(1, 2), complex(1.5, imag=2), complex(real=2.0), complex(imag=1.0), complex(), complex(True), (1j).__complex__())
print(1j == 1, 1j != 1j, (1 + 0j) == 1.0, (1 + 0j) == True, hash(1 + 0j) == hash(1), hash(complex(-1.0, 0.0)), hash(1j), {1 + 0j: "a"}[1 + 0j])
