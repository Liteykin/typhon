"""Setters and deleters that don't take what Python gives them."""


class Box:
    def __init__(self) -> None:
        self._size = 1

    @property
    def size(self) -> int:
        return self._size

    @size.setter
    def size(self) -> None:
        self._size = 2

    @property
    def width(self) -> int:
        return self._size

    @width.setter
    def width(self, value: int, *, more: int) -> None:
        self._size = value

    @width.deleter
    def width(self, value: int) -> None:
        self._size = value


box = Box()
box.size = 5
box.width = 5
del box.width
print(box.size)
