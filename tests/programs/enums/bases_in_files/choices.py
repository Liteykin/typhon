"""Enums without members, for `main.py`."""

from enum import Enum, IntFlag

LIMIT = 3


def helper(x: str) -> str:
    return x + "?"


class Choice(Enum):
    """All choices."""

    def label(self, size: int = LIMIT) -> str:
        return helper(self.name.lower()[:size])

    @property
    def others(self) -> int:
        return len(list(filter(lambda m: m is not self, type(self).everything())))

    @classmethod
    def everything(cls) -> "list[Choice]":
        return [m for m in cls]


class Access(IntFlag):
    R = 4
    W = 2
    RW = R | W


class Plain(Enum):
    LIMIT = 9
    MORE = LIMIT
