"""An `__init__` that returns something."""


class Written:
    def __init__(self, n: int) -> int:
        self.n = n
        return n


class Maybe:
    def __init__(self, n: int) -> int | None:
        self.n = n


class Bare:
    def __init__(self, n: int):
        self.n = n
        return n


print(Written(1).n, Maybe(2).n, Bare(3).n)
