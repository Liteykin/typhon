"""Examples can't be compared while `sys.stdout` is something else."""

import doctest
import io
import sys


def greet() -> None:
    """
    >>> print("hello")
    hello
    """


sys.stdout = io.StringIO()
doctest.testmod()
