"""The examples in a docstring say what a function takes."""

from doctest import testmod


def add(a, b):
    """
    >>> add(1, 2)
    3
    >>> add("a", 1)
    Traceback (most recent call last):
    TypeError: can only concatenate str (not "int") to str
    """
    return a + b


def twice(xs):
    """
    >>> twice([1.5, 2.5])
    [3.0, 5.0]
    >>> twice([])
    []
    """
    return [2 * x for x in xs]


def name(x):
    r"""
    >>> name("a")
    'a\\'
    """
    return x + "\\"


if __name__ == "__main__":
    testmod(verbose=True)
