"""A name with two underscores in a class and in its base."""


class Base:
    def __init__(self) -> None:
        self.__x = 1

    def show(self) -> int:
        return self.__x


class Below(Base):
    def __init__(self) -> None:
        super().__init__()
        self.__x = "a"
