"""A class whose base expects attributes that nothing sets."""

from dataclasses import dataclass


class Named:
    name: str
    size: int

    def show(self) -> None:
        print(self.name, self.size)


class Thing(Named):
    pass


@dataclass
class Left:
    x: int


@dataclass
class Right:
    y: int


class Both(Left, Right):
    pass


class Base:
    def go(self) -> int:
        return 1


class Middle(Base):
    def go(self) -> int:
        return super().go() + 1


class Other(Base):
    def go(self) -> int:
        return super().go() + 2


class All(Middle, Other):
    def go(self) -> int:
        return Middle.go(self) + Other.go(self)


Thing().show()
print(Both(1), All().go())
