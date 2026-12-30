"""Mistakes in the examples of a docstring are found, too."""

import doctest


def add(a: int, b: int) -> int:
    """
    >>> add(1, 2) + "a"
    3
    >>> addd(1, 2)
    3
    >>> x = add(1,
    ...         "b")
    """
    return a + b


def wrong(a):
    """
    >>> wrong(1)
    """
    return a


doctest.testmod()
