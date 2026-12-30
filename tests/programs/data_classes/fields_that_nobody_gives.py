"""Fields with `init=False` get their default, and `__post_init__` can change them."""

from dataclasses import dataclass, field


@dataclass
class Order:
    count: int
    price: int = field(init=False, default=3)
    notes: list[str] = field(init=False, default_factory=list)
    name: str = "tea"

    def __post_init__(self) -> None:
        self.price += self.count


def made_by(kinds: list[type[Order]]) -> None:
    for kind in kinds:
        print(kind(5))


print(Order(1), Order(2, "milk"))
made_by([Order])
