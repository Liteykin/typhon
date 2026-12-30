"""Directives, names that change their type, definitions inside of examples.

>>> import math
>>> math.floor(2.5)
2
>>> from collections import Counter
>>> Counter("abca").most_common(1)
[('a', 2)]
"""
import doctest


class Node:
    """
    >>> Node(1)  # doctest: +ELLIPSIS
    <...Node object at 0x...>
    >>> node = Node(1)
    >>> node.value = 5
    >>> node.value
    5
    >>> node.value += 1
    >>> print(node.value)
    6
    """

    def __init__(self, value: int) -> None:
        self.value = value


def numbers(n: int) -> list[int]:
    """
    >>> numbers(5) # doctest: +NORMALIZE_WHITESPACE
    [0,   1, 2,
     3, 4]
    >>> numbers(30) # doctest: +ELLIPSIS
    [0, 1, ..., 28, 29]
    >>> numbers(3) # doctest: +SKIP
    whatever
    >>> x = numbers(3)
    >>> x
    [0, 1, 2]
    >>> x = 5
    >>> x + 1
    6
    >>> x += 2
    >>> x
    7
    >>> x, y = "a", 2.5
    >>> x, y
    ('a', 2.5)
    >>> for x in numbers(2):
    ...     x
    0
    1
    >>> def helper(a: int) -> int:
    ...     return a * 2
    >>> helper(4)
    8
    >>> 1 == 1
    True
    >>> 1 < 2
    1
    >>> None
    >>> [i * i for i in range(4)]
    [0, 1, 4, 9]
    >>> sorted({3, 1, 2})
    [1, 2, 3]
    >>> {"a": [1, 2]}
    {'a': [1, 2]}
    >>> total = 0
    >>> for i in range(4):
    ...     total += i
    >>> total
    6
    >>> if total > 3:
    ...     print("big")
    ... else:
    ...     print("small")
    big
    >>> "text"
    'text'
    >>> x = 1; x
    1
    >>> numbers(-1)
    Traceback (most recent call last):
        ...
    ValueError: something else
    >>> numbers(-1) # doctest: +IGNORE_EXCEPTION_DETAIL
    Traceback (most recent call last):
        ...
    ValueError: something else
    >>> print("no newline", end="")
    no newline
    >>> print("  spaces  ")
      spaces  
    >>> try:
    ...     numbers(-1)
    ... except ValueError as error:
    ...     print("caught", error)
    caught negative
    """
    if n < 0:
        raise ValueError("negative")
    return list(range(n))


def later(x: "int | str") -> str:
    r"""
    >>> later("\n")
    "'\\n'"
    >>> later(5)
    '5'

    Text between.

        >>> later(6)
        '6'
    """
    return repr(x)


def none(x: int) -> int | None:
    """
    >>> none(1)
    1
    >>> none(0)
    >>> none(0) is None
    True
    """
    return x or None


if __name__ == "__main__":
    import sys

    print(doctest.testmod())
    print(doctest.testmod(name="numbers", verbose=True))
    print(doctest.testmod(optionflags=doctest.NORMALIZE_WHITESPACE | doctest.ELLIPSIS))
    print(doctest.testmod(optionflags=doctest.REPORT_ONLY_FIRST_FAILURE).failed)
