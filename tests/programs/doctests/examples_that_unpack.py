"""Examples that unpack values, define functions and give a name a value of another type."""

import doctest


def add_one(number: int) -> int:
    """
    >>> add_one(1)
    2
    >>> first, *rest = 1, 2, 3
    >>> rest
    [2, 3]
    >>> (a, b), c = (1, 2), 3
    >>> a + b + c
    6
    >>> def get() -> int: return first
    >>> first = 5
    >>> get()
    5
    >>> value = 1
    >>> value = "text"
    >>> value
    'text'
    >>> items = [0]
    >>> items[0], other = 5, 6
    >>> items, other
    ([5], 6)
    """
    return number + 1


print(doctest.testmod())
