"""What `vars` shows if `__slots__` has some of the attributes."""

import sys


class Slim:
    __slots__ = ("n", "__dict__")

    def __init__(self) -> None:
        self.n = len(sys.argv)
        self.more = "x"


class Below(Slim):
    def __init__(self) -> None:
        super().__init__()
        self.own = [1]


class Tight:
    __slots__ = ("a",)

    def __init__(self) -> None:
        self.a = 1


class Loose(Tight):
    def __init__(self) -> None:
        super().__init__()
        self.b = 2


print(vars(Slim()), vars(Below()), Below().__dict__, vars(Loose()))
s = Slim()
s.more = "y"
print(s.__dict__, s.n)
for x in [Slim(), Below()]:
    print(vars(x))
