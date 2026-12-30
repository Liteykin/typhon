"""Module text.

>>> twice(4)
9
"""
import doctest


class Wrong(Exception):
    pass


class Box:
    """A box.

    >>> b = Box(3)
    >>> b.size
    3
    >>> b
    Box(3)
    """

    def __init__(self, size: int) -> None:
        """
        >>> Box(1).size
        2
        """
        self.size = size

    def __repr__(self) -> str:
        return f"Box({self.size})"

    def grow(self, by: int = 1) -> "Box":
        """
        >>> Box(1).grow()
        Box(2)
        >>> Box(1).grow(by=5)
        Box(7)
        >>> b = Box(1)
        >>> b.grow().grow()
        Box(3)
        """
        return Box(self.size + by)

    @property
    def half(self) -> float:
        """
        >>> Box(3).half
        1.5
        """
        return self.size / 2

    @staticmethod
    def make() -> "Box":
        """
        >>> Box.make()
        Box(0)
        """
        return Box(0)

    @classmethod
    def other(cls) -> int:
        """No examples here."""
        return 1


def twice(x: int) -> int:
    """
    >>> twice(2)
    4
    >>> twice(3)
    7
    >>> print("a\\n\\nb")
    a
    b
    """
    return 2 * x


def inner(x: int) -> int:
    if x > 2:
        raise Wrong(f"too much: {x}")
    return x


def outer(x: int) -> int:
    """
    >>> outer(1)
    1
    >>> outer(5)
    5
    >>> outer(6)
    Traceback (most recent call last):
    ValueError: too much: 6
    >>> outer(7)
    Traceback (most recent call last):
        something
    Wrong: too much: 7
    >>> outer(7)
    Traceback (most recent call last):
        something
    __main__.Wrong: too much: 7
    >>> outer(0)
    Traceback (most recent call last):
        something
    __main__.Wrong: too much: 7
    """
    return inner(x)


def chained(text: str) -> int:
    """
    >>> chained("5")
    5
    >>> chained("x")
    5
    >>> chained("")
    """
    try:
        return int(text)
    except ValueError as error:
        if text:
            raise Wrong("no number") from error
        raise KeyError(text)


def silent() -> None:
    """
    >>> silent()
    1
    >>> [][1:]
    []
    """


if __name__ == "__main__":
    result = doctest.testmod()
    print(result.failed, result.attempted, result)
    print(doctest.testmod(verbose=True))
