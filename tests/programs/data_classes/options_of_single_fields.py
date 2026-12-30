"""Fields that a call gives by name only or never, and those that `==` or the hash leaves out."""

from dataclasses import dataclass, field


@dataclass
class Noted:
    size: int = field(default=1, metadata={"unit": "m"})
    name: str = field(default="a", doc="The name.")


@dataclass(kw_only=True)
class Mixed:
    early: int = 5
    first: int = field(kw_only=False)
    hidden: int = field(default=2, init=False, kw_only=True)


@dataclass(frozen=True)
class Key:
    size: int
    note: int = field(default=1, compare=False, hash=True)


@dataclass
class Own:
    size: int
    note: int = field(default=1, compare=False)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Own) and self.size == other.size


print(Noted(), Mixed(1), Mixed(1, early=2))
print(Key(1, 2) == Key(1, 3), hash(Key(1, 2)) == hash(Key(1, 2)), hash(Key(1, 2)) == hash(Key(1, 3)))
print(Own(1, 2) == Own(1), Own(2) == Own(1))
