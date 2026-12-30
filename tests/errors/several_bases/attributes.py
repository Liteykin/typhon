"""Attributes that nobody sets, or that the bases don't agree on."""


class Named:
    def __init__(self, name: str) -> None:
        self.name = name


class Counted:
    def __init__(self, count: int) -> None:
        self.count = count
        self.name = 5


class Sized:
    def __init__(self, size: int) -> None:
        self.size = size


class Forgets(Named, Sized):
    def __init__(self) -> None:
        super().__init__("a")


class Both(Named, Sized):
    def __init__(self) -> None:
        Named.__init__(self, "a")
        Sized.__init__(self, "b")


class Odd(Named, Counted):
    def __init__(self) -> None:
        Named.__init__(self, "a")
        Counted.__init__(self, 1)


print(Forgets().name, Both().size, Odd().name, Both().nothing)
