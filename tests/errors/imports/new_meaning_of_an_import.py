"""What Python has everywhere keeps the name that an import gives it, and so does `sys.exit`."""

from builtins import len as size
from sys import exit
from sys import exit as leave
from sys import exit as stop

size = 3


def leave() -> None:
    pass


class exit:
    pass


def change() -> None:
    global stop
    stop = 3
