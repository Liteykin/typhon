"""Methods below that don't fit what they replace."""

from dataclasses import dataclass, field


class Base:
    def one(self, a: int) -> int:
        return a

    def two(self, a: int, b: int = 1) -> int:
        return a + b

    @staticmethod
    def three() -> int:
        return 3

    @property
    def four(self) -> int:
        return 4

    @classmethod
    def five(cls) -> int:
        return 5


class Child(Base):
    def one(self, a: str) -> int:
        return len(a)

    def two(self, a: int) -> str:
        return "a"

    def three(self) -> int:
        return 3

    def four(self) -> int:
        return 4

    five = 5


@dataclass
class Data:
    a: set[int] = {1}
    b: list[int] = []
    c: dict[str, int] = {}
    d: list[int] = [1]
    e: int = field(default=1, default_factory=int)


class Again:
    def one(self) -> int:
        return 1

    def one(self) -> int:
        return 2


print(Child(), Data(), Again())
