"""Attributes that a method reads before `__init__` has set them, or that may have none."""


class Early:
    def __init__(self) -> None:
        print(self.size)
        self.size = 1


class Sometimes:
    def __init__(self, known: bool) -> None:
        if known:
            self.size = 1
        print(self.size)
        self.name = "a"


class ByMethod:
    def __init__(self) -> None:
        self.show()
        self.size = 1

    def show(self) -> None:
        print(self.size)


class Declared:
    size: int

    def __init__(self, known: bool) -> None:
        if known:
            self.size = 5

    def get(self) -> int:
        return self.size
