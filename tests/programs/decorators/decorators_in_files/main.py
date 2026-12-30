"""A decorator in another file, used by its name and through its module."""

from tools import logged
import tools


@logged
def add(a: int, b: int = 1) -> int:
    return a + b


@tools.logged
def shout(text: str) -> str:
    return text.upper()


print(add(1), add(1, b=4), shout("a"))
