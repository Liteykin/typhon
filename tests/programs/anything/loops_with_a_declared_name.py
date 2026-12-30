# The type of a name before a loop says what the list after `in` can hold.
import sys
from typing import Any


class Shape:
    pass


anything: Any
for anything in [Shape, int, len(sys.argv), "text"]:
    print(anything)


def show(count: int) -> None:
    value: object
    for value in [count, None, Shape]:
        print(value, value is Shape)
    part: int | str
    for part in [count, "a"]:
        print(part)


show(len(sys.argv))
