"""Methods that never return, and attributes that one of two classes can lack."""

from typing import NoReturn
import sys


class A:
    def stop(self) -> NoReturn:
        raise ValueError("a")


class B(A):
    def stop(self) -> NoReturn:
        raise KeyError("b")


def run(x: A) -> int:
    x.stop()


for x in [A(), B()]:
    try:
        run(x)
    except (ValueError, KeyError) as error:
        print(repr(error))


class Kept:
    def __init__(self) -> None:
        if len(sys.argv) > 5:
            self.size = 1


class Asked:
    @property
    def size(self) -> int:
        return 5


def show(x: Kept | Asked) -> None:
    try:
        print(x.size)
    except AttributeError as error:
        print(error)


show(Kept())
show(Asked())
