"""The examples of a docstring are read before the first one runs."""

import doctest


def twice(a: int) -> int:
    """
    >>> twice(2)
    4
    >>>twice('3')
    """
    return 2 * a


print("before")
try:
    doctest.testmod()
except ValueError as error:
    print(error)
