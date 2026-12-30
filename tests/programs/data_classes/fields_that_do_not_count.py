"""Fields that `==` leaves out, and that count for the hash all the same."""

from dataclasses import dataclass, field


@dataclass(frozen=True)
class Key:
    name: str
    version: int = field(default=1, compare=False, hash=True)


@dataclass
class Entry:
    name: str
    age: int = field(default=1, compare=False)
    uses: int = field(default=2, init=False, kw_only=True)

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Entry) and self.name == other.name


print(Key("a", 2) == Key("a", 3), hash(Key("a", 2)) == hash(Key("a", 2)), hash(Key("a", 2)) == hash(Key("a", 3)))
print(Entry("a", 2) == Entry("a"), Entry("a") == Entry("b"), Entry("c"))
