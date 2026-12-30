"""`super(Class, self)` goes on after that class, in the order of the object's own class."""


class Base:
    def __init__(self) -> None:
        self.log = ["Base"]

    def who(self) -> str:
        return "Base"

    @property
    def size(self) -> int:
        return 1

    @classmethod
    def made(cls) -> str:
        return "Base"


class Left(Base):
    def __init__(self) -> None:
        super(Left, self).__init__()
        self.log.append("Left")

    def who(self) -> str:
        return "Left>" + super(Left, self).who()

    @property
    def size(self) -> int:
        return super().size + 10

    @classmethod
    def made(cls) -> str:
        return "Left>" + super(Left, cls).made()


class Right(Base):
    def __init__(self) -> None:
        super().__init__()
        self.log.append("Right")

    def who(self) -> str:
        return "Right>" + super().who()

    @property
    def size(self) -> int:
        return super().size + 100

    @classmethod
    def made(cls) -> str:
        return "Right>" + super().made()


class Both(Left, Right):
    def __init__(self) -> None:
        super(Left, self).__init__()
        self.log.append("Both")

    def who(self) -> str:
        return "Both>" + super(Left, self).who()

    def all(self) -> list[str]:
        return [super().who(), super(Both, self).who(), super(Left, self).who(), super(Right, self).who()]

    @property
    def size(self) -> int:
        return super(Left, self).size + 1000

    @classmethod
    def made(cls) -> str:
        return "Both>" + super(Left, cls).made()


class Last(Both):
    def who(self) -> str:
        return "Last>" + super(Right, self).who() + super(Left, self).who()


for thing in (Base(), Left(), Right(), Both(), Last()):
    print(thing.log, thing.who(), thing.size, type(thing).made())
print(Both().all(), Last().all())
print(super(Left, Both()).who(), super(Both, Last()).who())
