"""A method raises the exception class that is defined inside of its own class."""


class Stack:
    class Empty(Exception):
        pass

    def __init__(self) -> None:
        self.items: list[int] = []

    def pop(self) -> int:
        if not self.items:
            raise self.Empty("nothing left")
        return self.items.pop()


Stack().pop()
