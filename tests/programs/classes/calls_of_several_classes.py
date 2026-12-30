"""Calls of a value that is one of several classes."""

import sys


class Usage(Exception):
    pass


class Wrong(Exception):
    def __init__(self, text: str) -> None:
        super().__init__(text.upper())


class Tokens:
    def __init__(self, words: list[str], error: type[Usage] | type[Wrong] = Usage) -> None:
        self.words = words
        self.error = error

    def first(self) -> str:
        if not self.words:
            raise self.error("nothing is left")
        return self.words.pop(0)


class Square:
    def __init__(self, size: int) -> None:
        self.size = size

    def area(self) -> int:
        return self.size**2


class Cube:
    def __init__(self, size: int) -> None:
        self.size = size

    def area(self) -> int:
        return 6 * self.size**2


def area(kind: type[Square] | type[Cube], size: int) -> int:
    return kind(size).area()


all: list[type[Usage] | type[Wrong]] = [Usage, Wrong]
for kind in all:
    tokens = Tokens(["a"], kind)
    print(tokens.first())
    try:
        tokens.first()
    except Usage as error:
        print("usage:", error)
    except Wrong as error:
        print("wrong:", error)
print(area(Square, 3), area(Cube, len(sys.argv)))
