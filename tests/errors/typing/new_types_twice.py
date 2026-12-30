"""A new type with two names, and one that nothing makes."""

from typing import NewType, TypeAlias

both = both_too = NewType("both", int)
Shown: TypeAlias = int | str


def k(a: Shown[int]) -> None:
    print(a)


k(Shown(5))
