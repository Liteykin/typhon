"""A name of the module is a class, a function or a variable, but only one of them."""


class Box:
    pass


def Box() -> int:
    return 1


def size() -> int:
    return 1


size = 5
count = 1


class count:
    pass


def show() -> None:
    pass


class show:
    pass


class Holder:
    level = 1

    def level(self) -> int:
        return 1

    def __init__(self) -> None:
        self.level = 2


class Mixed:
    def __init__(self) -> None:
        self.size = 1

    def size(self) -> int:
        return 1
