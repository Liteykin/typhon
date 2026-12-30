"""A class whose `__init__` doesn't call the one of its base, which sets an attribute."""


class Base:
    def __init__(self) -> None:
        self.size = 1


class Other(Base):
    def __init__(self) -> None:
        self.name = "a"


def size_of(base: Base) -> int:
    return base.size


print(Other().name)
print(size_of(Other()))
