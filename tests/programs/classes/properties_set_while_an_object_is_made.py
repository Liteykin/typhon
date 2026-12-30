"""A method that `__init__` calls sets a property, whose setter sets the attributes."""


class Square:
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
        self.area = size * size


class Larger(Square):
    def reset(self) -> None:
        super().reset()
        self.size = 7


print(Square().size, Square().area, Larger().area)
