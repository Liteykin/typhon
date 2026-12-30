"""Classes with a name that something else in the file has already."""


class Room:
    size = 1


class Room:
    width = 1


def Door() -> None: ...


class Door: ...


Wall = 5


class Wall: ...


class Roof: ...


def Roof() -> None: ...
