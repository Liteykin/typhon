"""Attributes that only the setter of a property gives a value, called by `__init__` or `__new__`."""


class Box:
    def __init__(self) -> None:
        self.reset()

    def reset(self) -> None:
        self.size = 5

    @property
    def size(self) -> int:
        return self._size

    @size.setter
    def size(self, size: int) -> None:
        self._size = size
        self.double = size * 2


class Large(Box):
    def reset(self) -> None:
        super().reset()
        self.size = 7


class Twice:
    def __new__(cls, count: int) -> "Twice":
        made = super().__new__(cls)
        made.count = count
        return made

    @property
    def count(self) -> int:
        return self.own

    @count.setter
    def count(self, count: int) -> None:
        self.own = count * 2


print(Box().size, Box().double, Large().double, Twice(4).count)
