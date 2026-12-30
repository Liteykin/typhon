"""An operator between objects whose classes both have a method for it, with different results."""


class Base:
    pass


class Left(Base):
    def __add__(self, other: Base) -> int:
        return 1


class Right(Left):
    def __radd__(self, other: Base) -> str:
        return "a"


class Money:
    def __add__(self, other: Money) -> Money:
        return self


class Coin:
    def __radd__(self, other: Money) -> int:
        return 1


def f(x: Left, y: Left, m: Money | None) -> None:
    print(x + y, Right() + x, x + Right())
    print(Money() + Coin(), m + Coin(), Coin() + Money())
