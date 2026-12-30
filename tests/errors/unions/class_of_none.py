"""`isinstance` with `None`, and `NoneType` without its import."""

from types import NoneType

print(isinstance(3, (int, None)))
kind = NoneType
number = 3
print(isinstance(number, (str, NoneType)))


def first(value: int | str | None) -> int:
    if isinstance(value, (int, NoneType)):
        return value
    return 0
