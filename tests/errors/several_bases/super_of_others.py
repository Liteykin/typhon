"""`super` for an object that can be of a class below, where another class comes next."""


class Base:
    def who(self) -> str:
        return "Base"


class Left(Base):
    def plain(self, other: "Left") -> str:
        self = other
        return super().who()

    def named(self, other: "Left") -> str:
        self = other
        return super(Left, self).who()

    def another(self, other: "Left") -> str:
        return super(Left, other).who()


class Right(Base):
    def who(self) -> str:
        return "Right>" + super().who()


class Both(Left, Right):
    pass


def next_of(left: Left) -> str:
    return super(Left, left).who()


print(Left().plain(Both()), Left().named(Both()), Both().another(Left()), next_of(Both()))
print(super().who())
