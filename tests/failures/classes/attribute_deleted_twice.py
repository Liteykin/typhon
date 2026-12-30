"""The object of a class below says its own name when an attribute is missing."""

import sys


class Base:
    def __init__(self, n: int) -> None:
        self.n = n

    def clear(self) -> None:
        del self.n


class Below(Base):
    pass


objects = [Base(1), Below(len(sys.argv))]
for one in objects:
    one.clear()
    print(hasattr(one, "n"))
for one in reversed(objects):
    one.clear()
