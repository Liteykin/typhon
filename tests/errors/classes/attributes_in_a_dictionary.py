"""Where `vars` doesn't work, and what can't be done with its dictionary."""

import sys


class A:
    n = 1

    def __init__(self, x: int) -> None:
        if x > 1:
            self.a = 1
            self.b = 2
        else:
            self.b = 2
            self.a = 1

    def grow(self) -> None:
        self.n = 5


class B:
    def __init__(self) -> None:
        self.x = 1

    def set(self, **more: int) -> None:
        self.__dict__.update(more)
        self.__dict__["y"] = 3
        vars(self)[sys.argv[0]] = 3


a = A(len(sys.argv))
print(vars(a), vars(3), vars([1]), vars("a"), vars(None), vars(A))
b = B()
print(vars(b).pop("x"), vars(b) < {"a": 1})
