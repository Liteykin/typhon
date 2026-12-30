"""What `__set_name__` gets, and when."""

import sys


class Named:
    def __init__(self, tag: str = "-") -> None:
        self.tag = tag
        self.names: list[str] = []

    def __set_name__(self, owner: type, name: str) -> None:
        print("named", owner.__name__, name, self.tag)
        self.names.append(name)


class Quiet:
    pass


def make(tag: str) -> Named:
    return Named(tag)


class Base:
    def __init_subclass__(cls) -> None:
        print("subclass", cls.__name__)


print("before")


class Both(Base):
    one = Named("one")
    two = one
    three = make("made")
    __private = Named("private")
    other = Quiet()
    count = len(sys.argv)
    items = [Named("inside")]
    known: Named = Named("declared")

    def names(self) -> list[str]:
        return self.one.names + self.__private.names


print(Both().names(), Both.two.names, Both.known.names)


class Late(Named):
    def __set_name__(self, owner: type, name: str) -> None:
        super().__set_name__(owner, name + "!")
        if name.startswith("bad"):
            raise ValueError(name)


class Fine:
    good = Late()


print(Fine.good.names)
