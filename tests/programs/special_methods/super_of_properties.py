"""`super()` for a property, a class attribute and a method of a class."""


class Base:
    kind = "base"

    @property
    def size(self) -> int:
        return 1

    @classmethod
    def make(cls) -> str:
        return f"Base.make for {cls.__name__}"

    @staticmethod
    def help() -> str:
        return "help"


class Below(Base):
    kind = "below"

    @property
    def size(self) -> int:
        return super().size + 1

    @classmethod
    def make(cls) -> str:
        return super().make() + " " + super().help() + " " + super().kind

    def show(self) -> str:
        return super().kind + super().help()


class Last(Below):
    @property
    def size(self) -> int:
        return super().size * 10


print(Last().size, Last.make(), Last().show(), Below().size)
