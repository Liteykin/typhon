"""Bases without members in another file."""

import choices
from choices import Access, Choice as Base, Plain

LIMIT = 77


def helper(x: str) -> str:
    return "wrong"


class Color(Base):
    LIMIT = "l"
    ORANGE = 2


class Fruit(choices.Choice):
    APPLE = 1
    ORANGE = 2


print(Color.ORANGE.label(), Color.LIMIT.label(size=2), Fruit.APPLE.label(1), Access.RW, Plain.MORE)
print(isinstance(Color.ORANGE, Base), isinstance(Fruit.APPLE, choices.Choice), Base.everything(), Color.everything())
