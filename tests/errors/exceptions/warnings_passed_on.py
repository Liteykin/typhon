"""`warnings.warn` as a value."""

import warnings
from collections.abc import Callable


def say(f: Callable[[str], None]) -> None:
    f("text")


say(warnings.warn)
w = warnings.warn
w("x")
