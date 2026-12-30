"""An attribute has one type in a class and in those below it."""


class Base:
    x: int = 1
    y: int

    def __init__(self) -> None:
        self.y = 1
        self.z: int = 1
        self.z: str = "a"


class Below(Base):
    x: str = "a"

    def __init__(self) -> None:
        super().__init__()
        self.y: str = "b"
