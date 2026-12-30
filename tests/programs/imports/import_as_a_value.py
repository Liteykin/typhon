"""`__import__("math")` without a statement."""


def double(x: int) -> int:
    """
    >>> double(2)
    4
    """
    return x * 2


print(__import__("math").sqrt(double(8)), __import__('os.path').path.join("a", "b"))
if __name__ == "__main__":
    print(__import__("doctest").testmod())
