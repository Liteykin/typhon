import io
import sys
from collections.abc import Callable


def show(how: Callable[[str], None]) -> None:
    how("text")


sys.stdout = io.StringIO()
show(print)
