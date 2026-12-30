"""A group with exits in it, made by a class with other attributes."""

from collections.abc import Sequence


class Note:
    def __init__(self, text: str) -> None:
        self.texts = [text]


class Stop(BaseException):
    pass


class Noted(BaseExceptionGroup, Note):
    def __init__(self, message: str, errors: Sequence[BaseException]) -> None:
        Note.__init__(self, message)
        self.count = len(errors)

    def derive(self, excs: Sequence[BaseException]) -> "Noted":
        return Noted(self.message + " again", excs)


def fail(number: int) -> None:
    if number == 0:
        raise Stop("now")
    raise ValueError(number)


errors: list[BaseException] = []
for number in range(3):
    try:
        fail(number)
    except (Stop, ValueError) as error:
        errors.append(error)
try:
    raise Noted("noted", errors)
except* Stop as group:
    print(repr(group), group.exceptions)
