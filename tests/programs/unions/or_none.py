"""`and`, `or` and `not` with values that can be `None`, and their texts in f-strings."""

from dataclasses import dataclass


@dataclass
class P:
    x: int


def p(n: int) -> P | None:
    return P(n) if n > 1 else None


def i(n: int) -> int | None:
    return n if n > 1 else None


def l(n: int) -> list[int] | None:
    return [0] * n if n > 0 else None


def t(n: int) -> tuple[int, str] | None:
    return (n, "x" * n) if n > 1 else None


def f(n: int) -> float | None:
    return n / 2 if n != 1 else None


for n in range(4):
    print(p(n) or P(7), i(n) or 9, l(n) or [5], t(n) or (0, ""), f(n) or 1.5, "x" * n or "none", l(n) and l(n + 1))
    print(p(n) and P(1) or P(2), None or n, (l(n) or [3])[0], not (l(n) or None), "a" if t(n) or n == 0 else "b")
    s = "é" * n or None
    print("a", "b", sep=s, end=s)
    print(
        ascii([s, "ü\n"]),
        f"{(1, s)!a} {[s]!r} {s!s:>5} {s!r:>5}",
        repr(s),
        str(s),
        ascii(s),
        [str(s), f"{s}"],
        str(n > 1),
        f"{n == 1}",
    )
