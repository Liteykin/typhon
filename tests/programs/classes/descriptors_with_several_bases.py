"""Descriptors of classes with several bases."""

import sys


class Asks:
    def __init__(self, text: str) -> None:
        self.text = text
        self.names: list[str] = []

    def __set_name__(self, owner: type, name: str) -> None:
        self.names.append(owner.__name__ + "." + name)

    def __get__(self, obj: object, owner: type) -> str:
        return f"{self.text} {owner.__name__} {self.names}"


class Checked:
    def __set_name__(self, owner: type, name: str) -> None:
        self.name = name

    def __get__(self, obj: "Sized", owner: type) -> int:
        return obj.sizes[self.name]

    def __set__(self, obj: "Sized", value: int) -> None:
        obj.sizes[self.name] = value


class Named:
    kind = Asks("named")

    def __init__(self) -> None:
        self.label = "x"


class Sized:
    size = Checked()
    kind = Asks("sized")

    def __init__(self) -> None:
        self.sizes: dict[str, int] = {}


class Both(Named, Sized):
    def __init__(self) -> None:
        Named.__init__(self)
        Sized.__init__(self)


class Other(Sized, Named):
    kind = Asks("other")

    def __init__(self) -> None:
        Named.__init__(self)
        Sized.__init__(self)


both, other, sized = Both(), Other(), Sized()
for thing in [both, other, sized]:
    thing.size = len(sys.argv) + 1
    thing.size += 5
    print(thing.size, thing.kind)
print(Named().kind, both.kind, other.kind, Both.kind, Other.kind)
