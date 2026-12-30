"""A program can have its own `run`, whatever the compiler calls its things."""


def run(n: int) -> int:
    """Counts up.

    >>> run(3)
    6
    >>> _run = run(2)
    >>> _run
    3
    >>> run(4)
    ...
    10
    """
    return sum(range(n + 1))


if __name__ == "__main__":
    import doctest

    print(doctest.testmod(verbose=True))
