"""A class below that has a value for all objects where its base has a property."""

from typing import ClassVar


class Base:
    @property
    def size(self) -> int:
        return 3


class Plain(Base):
    size = 5


class Typed(Base):
    size: int = 5


class Shared(Base):
    size: ClassVar[int] = 5
