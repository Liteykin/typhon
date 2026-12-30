"""`self` is another object on only some of the ways through a method."""


class Base:
    def who(self) -> str:
        return "Base"


class Left(Base):
    def one_of_them(self, other: "Left", wants_other: bool) -> str:
        if wants_other:
            self = other
        return self.who()


class Right(Base):
    def who(self) -> str:
        return "Right"


class Both(Left, Right):
    pass


print(Both().one_of_them(Left(), True))
