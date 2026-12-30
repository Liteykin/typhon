"""Warnings in all their forms, each shown once, and one that is raised."""

import sys
import warnings
from warnings import warn


class Slow(UserWarning):
    pass


class Old(DeprecationWarning):
    def __str__(self) -> str:
        return "too old"


one = len(sys.argv)


def half(number: int) -> int:
    if number % 2 == 1:
        warnings.warn(f"{number} is odd")
    return number // 2


class Table:
    def __init__(self, size: int) -> None:
        if size > 3:
            warn("this could take a while", Slow, stacklevel=1)
        self.size = size


# The same text from the same place is only shown once.
print([half(number) for number in (one, 2, 3, one, 3)])
tables = [Table(size) for size in range(6)]
warnings.warn("old", DeprecationWarning)
warnings.warn("later", PendingDeprecationWarning)
warnings.warn("imports", ImportWarning)
warnings.warn("files", ResourceWarning)
warnings.warn(
    "several lines of code",
    RuntimeWarning,
)
one += 1; warn("two\nlines"); warn(message="with names", category=FutureWarning)
warn(Old("a", one)); warn(Slow("an object"), None); warn(Slow("a", one))
try:
    warn("caught?", SyntaxWarning)
except Warning:
    print("never")
raise Slow("this one ends the program")
