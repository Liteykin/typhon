"""The `__str__` of the exception fails while Python prints the traceback."""


class Bad(Exception):
    def __init__(self, place: int) -> None:
        self.place = place

    def __str__(self) -> str:
        return str([1][self.place])


raise Bad(5)
