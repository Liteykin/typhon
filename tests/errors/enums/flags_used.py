"""Mistakes with flags that work."""

from enum import Flag, IntFlag, auto


class Perm(Flag):
    R = auto()
    W = auto()
    RW = R | W


class Texts(Flag):
    A = "a"


class Mode(IntFlag):
    A = auto()


def name(perm: Perm) -> str:
    match perm:
        case Perm.R:
            return "r"
        case Perm.W:
            return "w"
        case Perm.RW:
            return "rw"


def lower(perm: Perm) -> str:
    return perm.name.lower()


print(Perm.R | 1, 1 & Perm.W, 1 in Perm.RW, Perm.R < Perm.W, Perm.R + Perm.W)
print(Perm("R"), Mode.A | "x", Mode.A | True, Mode.A in Perm.R)
print(Perm.X, Perm.R == 1)


class More(Perm):
    X = 4
