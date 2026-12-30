"""Attributes that an object can lack. Strict mode wants to see that they are there."""

import sys


class Reader:
    def __init__(self, text: str) -> None:
        self.text = text

    def open(self) -> None:
        self.names = self.text.split()

    def close(self) -> None:
        del self.names

    def first(self) -> str:
        if not hasattr(self, "names"):
            return "closed"
        try:
            return self.names[0]
        except AttributeError, IndexError:
            return "nothing"


def show(reader: Reader, name: str) -> None:
    print(reader.names)
    print(getattr(reader, name))
    print(getattr(reader, name, None))
    print(hasattr(reader, name))


one = Reader("a b")
print(one.first())
one.open()
print(one.first())
if len(sys.argv) > 1:
    one.close()
show(one, "names")
one.close()
