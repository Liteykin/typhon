"""Examples in docstrings whose output is nearly what they say: letters, dots, empty lines and errors.

>>> print("ä€😀")
ä€😀
>>> print("ä€😀")
\\xe4\\u20ac\\U0001f600
>>> print("a", chr(9), "b")   # doctest: +NORMALIZE_WHITESPACE
a   b
>>> print("wrong \u00e4")
wrong \xe5
>>> 1 == 1
1
>>> 1 == 2
0
>>> 1 == 1    # doctest: +DONT_ACCEPT_TRUE_FOR_1
1
"""

import doctest


def dots() -> None:
    """
    >>> print("from one to ten")    # doctest: +ELLIPSIS
    from ... to ...
    >>> print("from one to ten")    # doctest: +ELLIPSIS
    fro...one...ten
    >>> print("from one to ten")    # doctest: +ELLIPSIS
    to...
    >>> print("from one to ten")    # doctest: +ELLIPSIS
    from...one
    >>> print("from one to ten")    # doctest: +ELLIPSIS
    from...two...ten
    >>> print("abc")    # doctest: +ELLIPSIS
    ab...bc
    >>> print("abc")    # doctest: +ELLIPSIS
    abcd
    """


def lines() -> None:
    """
    >>> print("a", "", "  ", "b", sep=chr(10))
    a
    <BLANKLINE>
    <BLANKLINE>
    b
    >>> print("a", "", "b", sep=chr(10))    # doctest: +DONT_ACCEPT_BLANKLINE
    a
    <BLANKLINE>
    b
    >>> print("a", "", "b", sep=chr(10))
    a
    <BLANKLINE>more
    b
    """


def errors(text: str) -> int:
    """
    >>> errors("5")
    5
    >>> 1 + "a"
    Traceback (most recent call last):
        ...
    TypeError: unsupported operand type(s) for +: 'int' and 'str'
    >>> errors("x")    # doctest: +IGNORE_EXCEPTION_DETAIL
    Traceback (most recent call last):
    ValueError: something else
    >>> errors("x")    # doctest: +IGNORE_EXCEPTION_DETAIL
    Traceback (most recent call last):
    some.module.ValueError
    >>> errors("x")    # doctest: +IGNORE_EXCEPTION_DETAIL
    Traceback (most recent call last):
    KeyError: something else
    >>> errors("x")    # doctest: +IGNORE_EXCEPTION_DETAIL
    5
    >>> errors("x")    # doctest: +ELLIPSIS
    Traceback (most recent call last):
        ...
    ValueError: invalid literal ...
    """
    return int(text)


print(doctest.testmod())
print(doctest.testmod(name="other", optionflags=doctest.ELLIPSIS | doctest.REPORT_ONLY_FIRST_FAILURE, report=False))
