"""Formats that only a running program knows, and `format_map`."""

import sys
from typing import Any, NamedTuple


class Money:
    def __init__(self, amount: float) -> None:
        self.amount = amount

    def __format__(self, how: str) -> str:
        return f"{self.amount:{how or '.2f'}} EUR"

    def __repr__(self) -> str:
        return f"Money({self.amount})"


class Point(NamedTuple):
    x: int
    y: int


ROW = "{:<8}|{:>6}|{:^7.2f}"
NAMED = "{name}: {price} ({count:03d})"
templates = [ROW, NAMED, *sys.argv[1:]]

print(templates[0].format("apple", 12, 3.14159))
print(templates[1].format(name="pear", price=Money(2.5), count=7))
print(templates[1].format_map({"name": "fig", "price": 1.5, "count": 2}))
print(NAMED.format_map({"name": "fig", "price": 1.5, "count": 2}))
row = ("a", 1, 2.0)
print("{:<3}{:>3}{:>6.1f}".format(*row))
print("{} {}".format(*[1, 2]), "{a}-{b}".format(**{"a": 1, "b": 2}))
print("{a} {b[0]} {c[k]!r:>5} {a:{b[1]}}".format_map({"a": 1, "b": [2, 4], "c": {"k": "v"}}))
values = {"x": 1, "y": 2}
print("{x} {y:>{x}} {{}}".format_map(values))
print("{0!r} {0!s} {0} {0:.0f} {1[0]} {1[1]}".format(*(Money(3.25), Point(4, 5))))


def fill(template: str, *values: int | str, **named: int | str) -> str:
    try:
        return template.format(*values, **named)
    except (ValueError, IndexError, KeyError) as error:
        return f"{type(error).__name__}: {error}"


for template in [
    "", "{}", "{} {}", "{0} {1} {0}", "{0} {}", "{} {0}", "{", "}", "{{}}", "{{{}}}", "{!r}", "{!x}", "{!", "{!r",
    "{!rr}", "{:>{}}", "{:{}}", "{:{:{}}}", "{a}", "{b}", "{a!r:>6}", "{ }", "{5}", "{:d}", "{0", "{0:", "{0:{",
    "{0[", "{0[}", "a{{b", "a}}b", "a}b", "{:%}", "{99999999999999999999}", "{0!}", "{:\u00e9<5}",
    "{\u0665}", "{a:{a}}", "x" * 5 + "{0:5}", "{0:,}", "{!s:>4}",
]:
    print(repr(template), "->", fill(template, "7", 8, a="q"), "|", fill(template, 7, 12))
print(float.from_number(3), float.from_number(2.5), float.from_number(True))
data = bytearray(b"abcdef")
print(data.take_bytes(2), data, data.take_bytes(-1), data, data.take_bytes(), data)
data = bytearray(b"abc")
data.resize(5)
print(data, len(data))
data.resize(1)
print(data)
for n in (5, -9):
    try:
        data.take_bytes(n)
    except IndexError as error:
        print(error)
try:
    data.resize(-1)
except ValueError as error:
    print(error)

SPECS = [
    "", ">8", "*^12", "=+12", "08", "012,", "+", " ", "-", "#x", "#010b", "_b", "o", "X", "c", "d", "n", ",", "_", ",.2f",
    "12.3e", ".3g", "#.3g", ".0%", "z.0f", "+.1E", "G", ".2", ".4,f", "10.6_f", "s", "5s", ".1", "<<5", "q", ",x", ",,", ",_", ".",
    "5.q", "=", "z", "zz", "99999999999999999999", "0=9", "é^9",
]


def write(value: Any, how: str) -> str:
    try:
        return format(value, how)
    except (ValueError, OverflowError, TypeError) as error:
        return f"{type(error).__name__}: {error}"


for how in SPECS:
    for value in (42, -1234567, 2**70, True, 3.0, -0.0, 1234.5678, 1e100, float("inf"), "héllo", None, [1]):
        print(repr(how), repr(value), "->", write(value, how))
