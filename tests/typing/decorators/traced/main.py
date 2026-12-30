"""A decorator in a file of its own, used by its name and through its module."""

from tools import logged
import tools


@logged
def add(a, b=1):
    return a + b


@tools.logged
def shout(text):
    return text.upper()


print(add(1), add(1, b=4), shout("a"))
