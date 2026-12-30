"""An option of an example that Python doesn't know."""

import doctest


def twice(a: int) -> int:
    """
    >>> twice(2)  # doctest: +ELLIPSIS +DOTS
    4
    """
    return 2 * a


try:
    doctest.testmod()
except ValueError as error:
    print(error)
