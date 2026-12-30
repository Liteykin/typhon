"""A method of `__dict__` that needs no object."""


class Room:
    def __init__(self) -> None:
        self.size = 1


print(Room().__dict__.fromkeys(["a"]))
