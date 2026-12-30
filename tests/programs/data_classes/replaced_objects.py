"""`replace` for data classes and `_replace` for named tuples."""

import dataclasses
from dataclasses import dataclass, field, replace
from typing import NamedTuple


@dataclass(frozen=True)
class Point:
    x: int
    y: int = 0
    tags: list[str] = field(default_factory=list)


@dataclass
class Account:
    owner: str
    balance: float = 0.0

    def __post_init__(self) -> None:
        if self.balance < 0:
            raise ValueError("overdrawn")
        self.owner = self.owner.title()


class Token(NamedTuple):
    kind: str
    pos: int | None = None

    def moved(self) -> "Token":
        return self._replace(pos=(self.pos or 0) + 1)


def loud(n: int) -> int:
    print("loud", n)
    return n


p = Point(1, 2, ["a"])
q = replace(p, y=loud(5), x=loud(6))
q.tags.append("b")
print(p, q, replace(p), dataclasses.replace(q, tags=[]))
a = Account("ann", 5.0)
b = replace(a, owner="bob bee")
b.balance += 1.5
print(a, b, a is b)
try:
    replace(b, balance=-1.0)
except ValueError as e:
    print(e)
t = Token("x")
print(t._replace(kind="y"), t.moved().moved(), t._replace(pos=None), t)
