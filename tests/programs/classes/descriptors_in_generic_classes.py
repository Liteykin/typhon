"""Descriptors of classes with type parameters, which get the class without its types."""

import sys


class Asks:
    def __get__(self, obj: object, owner: type) -> str:
        return owner.__name__ + ("!" if owner is Box else "") + ("?" if owner is Below or owner == More else "")


class Plain:
    kind = Asks()


class Box[T](Plain):
    def __init__(self, item: T) -> None:
        self.item = item


class Below(Box[int]):
    pass


class More[T](Box[T]):
    pass


def show(things: list[Plain]) -> None:
    print([thing.kind for thing in things])


show([Plain(), Box(3), Box("a"), Below(2), More(2.5), More("b"), More(3)])
print(Box("a").kind, More(2).kind, Below(3).kind, Plain.kind, Below.kind)
