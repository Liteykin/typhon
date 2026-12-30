"""What a group of exceptions, or a class of the program below one, can't do."""

from collections.abc import Sequence


class Batch(ExceptionGroup):
    def __init__(self, message: str, exceptions: Sequence[Exception], number: int = 0) -> None:
        super().__init__(message, exceptions)
        self.number = number


class Named(ExceptionGroup):
    def __init__(self, message: str, exceptions: Sequence[Exception]) -> None:
        self.message = message


class Mixin:
    def __init__(self, message: str, exceptions: Sequence[Exception]) -> None:
        self.text = message


class Mixed(Mixin, ExceptionGroup):
    pass


both = ("a", [ValueError(1)])
print(Batch("a", [ValueError(1)], 3).number)
print(Batch("a", exceptions=[ValueError(1)]).number)
print(Batch(*both))
print(Mixed("a", [ValueError(1)]).text)
print(ExceptionGroup("a", [SystemExit(1)]), BaseExceptionGroup("a", [1]))
print(BaseExceptionGroup("a", KeyError(1)))
