"""Flags with methods of their own."""

from enum import Flag, IntFlag, auto


class Perm(Flag):
    R = auto()
    W = auto()
    X = auto()
    RW = R | W

    def label(self) -> str:
        return "+".join(m.name.lower() for m in self if m.name is not None)

    @property
    def can_write(self) -> bool:
        return Perm.W in self

    @classmethod
    def all(cls) -> "Perm":
        return cls.R | cls.W | cls.X

    @classmethod
    def parse(cls, text: str) -> "Perm":
        result = cls(0)
        for c in text:
            result |= cls[c.upper()]
        return result

    def __str__(self) -> str:
        return self.label() or "none"


print(Perm.RW.label(), Perm.R.can_write, Perm.all(), Perm.parse("rx"), Perm(0), repr(Perm.R), [Perm.X])


class M(IntFlag):
    A = 1
    B = 2

    @classmethod
    def _missing_(cls, value: object) -> "M":
        print("missing", value)
        return cls.A


print(M(1), M(3))
