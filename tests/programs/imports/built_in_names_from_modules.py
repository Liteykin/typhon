"""What is built in has a module too, and can come from there with another name."""

from builtins import len as size
from io import open as start
import builtins
import math
import os


class Circle:
    def around(self) -> float:
        import math

        return round(math.pi, 2)


def as_text() -> str:
    from json import dumps

    json = 5
    return dumps([json])


def read() -> int:
    with start(os.devnull) as file:
        return size(file.read())


print(builtins.len("abc"), size("abcd"), read())
print(Circle().around(), round(math.tau, 2), as_text())
