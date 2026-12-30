"""An error in `__set_name__` gets a note about the class and the attribute."""

import sys


class Field:
    def __set_name__(self, owner: type, name: str) -> None:
        self.check(name)

    def check(self, name: str) -> None:
        print("fine:", name)


class Short(Field):
    def check(self, name: str) -> None:
        print(["a", "b"][len(name) - len(sys.argv)])


def field(size: int) -> Field:
    return Short() if size == 1 else Field()


class Row:
    first = field(0)
    ab = field(len(sys.argv))
    __size = field(1)
