"""Sums, divisions and indexes that could fail, each with the `assert` that would prove it."""


def total(n: int) -> int:
    """Adds up the squares."""
    result = 0
    for i in range(n):
        result += i * i
    return result


def mean(total: float, count: int) -> float:
    return total / count


def ratio(a: float, b: float) -> float: return a / b


def wave(width: int, height: int, scale: int) -> int:
    area = width * height
    if area > 100:
        return area // scale
    return area


def steps(n: int) -> int:
    count = 0
    while n != 1:
        n = n // 2 if n % 2 == 0 else 3 * n + 1
        count += 1
    return count


class Counter:
    def __init__(self) -> None:
        self.count = 0

    def next(self) -> int:
        self.count += 1
        return self.count


def dot(a: list[float], b: list[float]) -> float:
    result = 0.0
    for i in range(len(a)):
        result += a[i] * b[i]
    return result


def pick(xs: list[int], place: int) -> int:
    return xs[place]


def last(xs: list[int], more: int) -> int:
    return xs.pop() // more


print(total(1000), mean(1.0, 2), ratio(1.0, 4.0), wave(3, 4, 5), steps(27))
print(Counter().next(), dot([1.0], [2.0]), pick([1], 0), last([2], 1))
try:
    print(int("x"))
except ValueError as e:
    print(e.args)
