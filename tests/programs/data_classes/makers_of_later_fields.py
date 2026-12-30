"""A field that `__init__` doesn't take, before one with a `default_factory`."""

from dataclasses import dataclass, field


def numbers() -> list[int]:
    found: list[int] = []
    for number in range(3):
        if number != 1:
            found.append(number)
    return found


@dataclass
class Point:
    x: int
    total: int = field(init=False)
    tags: list[int] = field(default_factory=numbers)

    def __post_init__(self) -> None:
        self.total = self.x


print(Point(1))
print(Point(1, [2]), Point(2, tags=[1]))
