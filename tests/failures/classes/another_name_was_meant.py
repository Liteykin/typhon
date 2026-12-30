"""The traceback says which attribute was probably meant, but `str` doesn't."""

import sys

few = len(sys.argv) < 5


class Part:
    def __init__(self) -> None:
        self.size = 1


class Box:
    def __init__(self, name: str) -> None:
        self._weight = 1
        self.part = Part()
        self.names = [name]
        if not few:
            self.name = name
            self.size = 2
            self.weight = 3
            self.colour = "red"
        if name == "b":
            self.nam = name

    def weigh(self) -> int:
        return self.weight


def attempt(number: int, box: Box) -> None:
    try:
        match number:
            case 0:
                print(box.name)
            case 1:
                print(box.size)
            case 2:
                print(box.weight)
            case 3:
                print(box.weigh())
            case 4:
                print(box.colour)
            case 5:
                del box.name
            case 6:
                print(getattr(box, "nameS"[number - 6:]))
            case _:
                print(ValueError(number).__notes__)
    except AttributeError as error:
        print(error, error.args)
        raise ValueError(number)


def attempts(number: int) -> None:
    if number == 8:
        return
    try:
        attempt(number, Box("ab"[number % 2]))
    finally:
        attempts(number + 1)


attempts(0)
print(Box("a").name)
