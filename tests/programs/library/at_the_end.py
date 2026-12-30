"""Functions that `atexit` calls at the end of the program."""

import atexit
import sys


def bye(name: str, *, mark: str = ".") -> None:
    print("bye", name + mark)


@atexit.register
def last() -> None:
    print("last")


atexit.register(bye, "one")
atexit.register(bye, "two", mark="!")
atexit.register(bye, name="three")
atexit.register(print, "with", "all", sep="-")
atexit.register(len, [1, 2])
atexit.register(str.upper, "abc")


def bad() -> None:
    raise ValueError("bad")


atexit.register(bad)


def gone() -> None:
    print("never")


atexit.register(gone)
atexit.unregister(gone)
print("work")


class Closing:
    """Something with a method for the end."""

    def __init__(self) -> None:
        self.open = ["file", "socket"]

    def add(self, name: str) -> None:
        self.open.append(name)

    def close(self) -> None:
        while self.open:
            print("close", self.open.pop())


closing = Closing()
atexit.register(closing.close)
atexit.register(closing.add, "pipe")
atexit.register(lambda: print("a lambda"))
for number in range(2):
    atexit.register(bye, str(number))
try:
    [1][len(sys.argv)]
except IndexError:
    print("caught")
print("end")
sys.exit(len(sys.argv) - 1)
