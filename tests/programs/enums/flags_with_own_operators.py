"""Flags with operators of their own."""

from enum import Flag


class Perm(Flag):
    R = 1
    W = 2

    @classmethod
    def _missing_(cls, value: object) -> Perm:
        if isinstance(value, str):
            return cls[value]
        return super()._missing_(value)

    def __or__(self, other: Perm) -> Perm:
        print("or")
        return super().__or__(other)

    def __contains__(self, other: Perm) -> bool:  # typhon guessed: return
        print("in")
        return super().__contains__(other)

    def __bool__(self) -> bool:  # typhon guessed: return
        return super().__bool__()


print(Perm("R"), Perm.R | Perm.W, Perm.R in Perm.W, bool(Perm.R))
