"""`namedtuple` with names and defaults that aren't written out."""

from collections import namedtuple
from typing import NamedTuple

names = ["a", "b"]
A = namedtuple("A", names)
B = namedtuple("B", ["a", "class"])
C = namedtuple("C", "a 1b")
D = namedtuple("D", ["a"], defaults=(1))
E = namedtuple("E", ["a"], defaults=[1] * len(names))
F = namedtuple()
G = namedtuple("G", ["a\x62"])
H = namedtuple("H", ["a", "b"], defaults=[1, 2, 3])


def f() -> None:
    I = namedtuple("I", ["a"])


class J(NamedTuple):
    pass
