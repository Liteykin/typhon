"""Frozen data classes with a list can't be keys, whether some attribute doesn't count or not."""

from dataclasses import dataclass, field


@dataclass(frozen=True)
class Plain:
    words: list[str]


@dataclass(frozen=True)
class Counted:
    words: list[str]
    visits: int = field(default=0, compare=False)


print({Plain([]): 1})
print({Counted([])})
print(hash(Counted([])))
