"""Cooperative `__init__` with names that are handed on."""
from typing import Any


class Base:
    def __init__(self, **kwargs: Any) -> None:
        super().__init__(**kwargs)
        self.base = True


class Named(Base):
    def __init__(self, name: str, **kwargs: Any) -> None:
        super().__init__(**kwargs)
        self.name = name


class Sized(Base):
    def __init__(self, size: int, **kwargs: Any) -> None:
        super().__init__(**kwargs)
        self.size = size


class Box(Named, Sized):
    def __init__(self, name: str, size: int, color: str = "red") -> None:
        super().__init__(name=name, size=size)
        self.color = color


box = Box("b", 3)
print(box.name, box.size, box.color, box.base)
print(Box("c", 4, color="blue").color)
