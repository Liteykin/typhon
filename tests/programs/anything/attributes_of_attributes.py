"""An attribute of an attribute that can be anything."""

import sys
from typing import Any


class Part:
    def __init__(self, name: str) -> None:
        self.name = name

    def shout(self) -> str:
        return self.name.upper()


class Pair:
    def __init__(self) -> None:
        self.size = 2**70
        self.name = 5.5
        self.inner: Any = Part("inside")


class Box:
    def __init__(self, value: Any) -> None:
        self.value = value


def show(box: Box) -> None:
    print(box.value.name)


def main(count: int) -> None:
    box = Box(Part("part" * count))
    show(box)
    print(box.value.name, box.value.shout())
    box.value = Pair()
    show(box)
    print(box.value.size, box.value.inner.name, box.value.inner.shout())
    for value in [None, 3, "text"]:
        box.value = value
        try:
            print(box.value.name)
        except AttributeError as error:
            print(error)


main(len(sys.argv))
