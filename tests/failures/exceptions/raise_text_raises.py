"""The `__str__` of the exception raises another one while Python prints the traceback."""


class Bad(Exception):
    def __str__(self) -> str:
        raise OSError("no text")


class Part:
    def __repr__(self) -> str:
        raise OSError("no text either")


try:
    raise ValueError(Part())
except ValueError:
    raise Bad()
