"""Attributes that `__init__` or a method that it calls reads before they are set."""


class Early:
    def __init__(self) -> None:
        print(self.name)
        self.name = "a"


class Later:
    def __init__(self) -> None:
        self.show()
        self.name = "a"

    def show(self) -> None:
        print(self.name)
