"""Attributes that a member doesn't have."""

from enum import Enum


class Ok(Enum):
    A = 1

    def __init__(self, x: int) -> None:
        self.x = x


print(Ok.A.y)
print(vars(Ok.A))
print(Ok.A.__dict__)
