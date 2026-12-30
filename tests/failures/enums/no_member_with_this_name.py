"""`__members__` without the name."""

import sys
from enum import Enum


class Base(Enum):
    @classmethod
    def find(cls, name: str) -> object:
        return cls.__members__[name]


class Color(Base):
    RED = 1


print(Color.find("RED"))
print(Color.find("GREEN" * len(sys.argv)))
