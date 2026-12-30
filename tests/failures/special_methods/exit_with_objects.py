"""What functions and the module have when `sys.exit` ends the program."""

import sys


class A:
    def __init__(self, name: str) -> None:
        self.name = name
        self.other: A | None = None

    def __del__(self) -> None:
        print("del", self.name)


def leave(depth: int) -> None:
    here = A(f"here{depth}")
    if depth:
        leave(depth - 1)
    print("leaves", here.name)
    sys.exit(1)


early, late = A("early"), A("late")
c1, c2 = A("c1"), A("c2")
c1.other, c2.other = c2, c1
loose1, loose2 = A("loose1"), A("loose2")
loose1.other, loose2.other = loose2, loose1
del loose1, loose2
leave(0)
