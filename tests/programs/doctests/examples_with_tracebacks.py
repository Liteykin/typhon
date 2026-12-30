"""Examples that raise something else than they say, with the whole traceback in the report."""

import doctest
import math


class Bad:
    def __init__(self, n: int) -> None:
        self.items = [1, 2, 3]
        self.n = n

    def get(self, at: int) -> int:
        return self.items[at]

    def div(self, by: int) -> float:
        return self.n / by

    def add(self, by: int) -> "Bad":
        assert by < 5, f"no {by}"
        return Bad(self.n + by)


def one(n: int, xs: list[int], names: dict[str, int]) -> int | float:
    """
    >>> xs = [1, 2, 3]
    >>> names = {"a": 1}
    >>> for i in range(24):
    ...     print(i, one(i, xs, names))
    >>> one(0, xs, names)
    >>> one(1, xs, names)
    >>> one(2, xs, names)
    >>> one(3, xs, names)
    >>> one(4, xs, names)
    >>> one(5, xs, names)
    >>> one(6, xs, names)
    >>> one(7, xs, names)
    >>> one(8, xs, names)
    >>> one(9, xs, names)
    >>> one(10, xs, names)
    >>> one(11, xs, names)
    >>> one(12, xs, names)
    >>> one(13, xs, names)
    >>> one(14, xs, names)
    >>> one(15, xs, names)
    >>> one(16, xs, names)
    >>> one(17, xs, names)
    >>> one(18, xs, names)
    >>> one(19, xs, names)
    >>> one(20, xs, names)
    >>> one(21, xs, names)
    >>> xs[7] + 1
    >>> 1 / 0
    >>> Bad(3).get(9)
    >>> Bad(3).add(
    ...     1
    ... ).add(8).add(1)
    >>> print(Bad(1).get(1),
    ...       Bad(2).get(7),
    ...       Bad(3).get(3))
    """
    zero = len(xs) - 3
    bad = list(names)[0]
    if n == 0:
        return n / zero
    if n == 1:
        return xs[n + 5]  # a comment
    if n == 2:
        x = names["b"]
        return x
    if n == 3:
        return names["a"] + names["ä"] * 2
    if n == 4:
        return math.sqrt(n - 10)
    if n == 5:
        return int(bad)
    if n == 6:
        x = int(bad)
        return x
    if n == 7:
        x, y = int(bad), 2
        return x + y
    if n == 8:
        x = 5
        x //= zero
        return x
    if n == 9:
        return (n + 5) % zero + 1
    if n == 10:
        return 2 + (3 * n) // zero
    if n == 11: return Bad(3).get(11)
    if n == 12:
        return (
            n
            / zero
        )
    if n == 13:
        return Bad(3).add(1).add(
            12
        ).n
    if n == 14:
        return max(
            1,
            2,
            int(bad),
            4,
            5,
            6,
        )
    if n == 15:
        return len("äöü") + int("äöü" + "ß")
    if n == 16:
        return len("日本") + int("日本")
    if n == 17:
        xs[10] = 5
    if n == 18:
        assert n == 5
    if n == 19:
        assert n == 5, "text"
    if n == 20:
        raise ValueError(
            "long"
        )
    if n == 21:
        raise ValueError
    return -xs[n - 100] if n > 50 else [x for x in xs if x > 5][0]


if __name__ == "__main__":
    doctest.testmod()
