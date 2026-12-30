"""A method that a class with several bases has too gives `self` another object."""


class Base:
    def __init__(self, n: int) -> None:
        self.n = n

    def who(self) -> str:
        return f"Base({self.n})"


class Left(Base):
    def read(self, other: "Left") -> int:
        self = other
        return self.n

    def twice(self, other: "Left") -> str:
        text = self.who()
        self = other
        return f"{text} {self.who()}"

    def change(self, other: "Left") -> None:
        self = other
        self.n += 10

    def next(self) -> str:
        self = Left(self.n + 1)
        return self.who()


class Right(Base):
    def who(self) -> str:
        return "Right > " + super().who()


class Both(Left, Right):
    pass


for one in Left(1), Both(2):
    for other in Left(3), Both(4):
        one.change(other)
        print(one.read(other), one.twice(other), one.next(), one.n, other.n)
