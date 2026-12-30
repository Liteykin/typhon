"""Classes below others that replace a property, its setter, or a method, and call what they replace."""


class Base:
    def __init__(self, size: int) -> None:
        self._size = size

    @property
    def size(self) -> int:
        return self._size

    @size.setter
    def size(self, value: int) -> None:
        self._size = value

    @size.deleter
    def size(self) -> None:
        self._size = 0

    @classmethod
    def make(cls) -> "Base":
        return Base(1)

    @staticmethod
    def unit() -> str:
        return "m"

    def show(self) -> str:
        return f"{self.size} {self.unit()}"


class Child(Base):
    def __init__(self) -> None:
        super().__init__(5)
        self.size += 1

    @property
    def size(self) -> int:
        return super().size * 10

    @size.setter
    def size(self, value: int) -> None:
        self._size = value // 10

    @size.deleter
    def size(self) -> None:
        self._size = -1

    @classmethod
    def make(cls) -> "Child":
        return cls()

    @staticmethod
    def unit() -> str:
        return super(Child, Child).unit() + "m"

    def show(self) -> str:
        return super().show() + "!" + super(Child, self).show()


base, child = Base.make(), Child.make()
base.size += 2
child.size = 70
print(base.show(), child.show(), child.size)
del base.size
del child.size
print(base.size, child.size, Child.unit())
