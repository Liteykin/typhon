"""What `super().name` reads."""

import sys


class Base:
    limit = 3
    words = ["one", "two"]

    def __init__(self) -> None:
        self.n = len(sys.argv)

    @property
    def word(self) -> str:
        return "a" * self.n

    @property
    def total(self) -> int:
        return self.n * 10


class Middle(Base):
    limit = 4

    @property
    def word(self) -> str:
        return super().word + "b"


class Last[T](Middle):
    limit = 5

    def __init__(self, item: T) -> None:
        super().__init__()
        self.item = item
        self.first = super().total

    @property
    def word(self) -> str:
        return super().word + "c"

    @property
    def total(self) -> int:
        return super().total + super().limit

    def limits(self) -> list[int]:
        return [self.limit, super().limit, super(Middle, self).limit]

    @classmethod
    def named(cls) -> str:
        return super().words[0] + super(Middle, cls).words[1]


last = Last("x")
print(last.word, last.total, last.first, last.limits(), Last(2.5).word)
print(Last.named(), Middle().word)
Base.limit = 30
print(last.limits(), last.total)
