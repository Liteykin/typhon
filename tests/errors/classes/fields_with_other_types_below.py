"""Attributes that a class below declares with another type."""


class Base:
    def __init__(self) -> None:
        self.size = 1
        self.name: str | None = None
        self.values: list[int] = []


class Child(Base):
    size: str
    name: str

    def __init__(self) -> None:
        super().__init__()
        self.size = "a"
        self.name = "b"
        self.values = ["a"]


print(Child().size)
