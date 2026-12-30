"""Only the `__init__` of the first base runs, so the other one sets nothing."""


class First:
    def __init__(self) -> None:
        self.one = 1


class Second:
    def __init__(self) -> None:
        self.two = 2


class Both(First, Second):
    pass


print(Both().one)
print(Both().two)
