"""An `__init__` that sets an attribute whose setter sets others."""


class Base:
    def __init__(self) -> None:
        self.size = 1

    @property
    def size(self) -> int:
        return self._size

    @size.setter
    def size(self, value: int) -> None:
        self._size = value
        self.note = f"set {value}"


class Below(Base):
    def __init__(self) -> None:
        self.size = 5
        print(self.note, self._size)
        super().__init__()
        print(self.note, self.size)


Below()
