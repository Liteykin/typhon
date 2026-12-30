"""A program that puts its own functions in the place of those that show warnings, and uses the old ones."""

import sys
import warnings
from typing import TextIO

shown: list[str] = []
standard = warnings.showwarning


def show(
    message: Warning, category: type[Warning], filename: str, lineno: int, file: TextIO | None = None,
    line: str | None = None,
) -> None:
    shown.append(f"{category.__name__}: {message}")
    standard(message, category, "shown.py", lineno, sys.stdout, line)


def short(
    message: Warning | str, category: type[Warning], filename: str, lineno: int, line: str | None = None
) -> str:
    return f"{category.__name__} at {lineno}: {message}\n"


warnings.simplefilter("always")
warnings.showwarning = show
warnings.warn_explicit("first", UserWarning, "a.py", 3)
old_format = warnings.formatwarning
warnings.formatwarning = short
warnings.warn_explicit("second", RuntimeWarning, "a.py", 4)
warnings.showwarning = standard
warnings.showwarning(UserWarning("third"), UserWarning, "a.py", 5, sys.stdout, None)
print(shown)
print(repr(old_format("fourth", UserWarning, "a.py", 6, "code")))
