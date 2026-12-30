"""Reads of `super().name` that find nothing, or that nothing can answer yet."""


class Asks:
    def __get__(self, obj: object, owner: type) -> int:
        return 1


class Base:
    asked = Asks()

    def __init__(self) -> None:
        self.own = 1

    def go(self) -> int:
        return 1


class Below(Base):
    def read(self) -> int:
        run = super().go
        return super().asked + super().own + super().missing + run()


print(Below().read())
