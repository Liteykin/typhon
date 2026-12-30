"""Exceptions in functions that go on with numbers beyond 64 bits."""


def f(n: int) -> int:
    if n > 2 ** 70:
        raise ValueError("huge")
    return n * n


def g(n: int) -> int:
    try:
        return f(n)
    except ValueError as e:
        print(e)
        return -1


print(g(3), g(2 ** 40), g(2 ** 80))


def h(xs: list[int], i: int) -> int:
    try:
        return xs[i * 3]
    except IndexError as e:
        print("index", e)
        return 0


print(h([1, 2, 3, 4], 1), h([1], 2), h([1], 2 ** 62), h([1], -(2 ** 65)))


def k(a: int, b: int) -> float:
    try:
        return a / b
    except OverflowError as e:
        print("o", e)
    except ZeroDivisionError as e:
        print("z", e)
    return 0.5


print(k(1, 2), k(10 ** 400, 3), k(1, 0), k(10 ** 400, 10 ** 399), k(3, 10 ** 400))


def r(s: str, n: int) -> int:
    try:
        return len(s * n)
    except OverflowError as e:
        print("r", e)
        return -1


def p(a: int, b: int) -> int:
    try:
        return a // b + a % b + (a << b)
    except ZeroDivisionError as e:
        return 0
    except ValueError as e:
        print("p", e)
        return 1


print(p(7, 2), p(7, 0), p(7, -1), p(2 ** 90, 5), p(2 ** 90, 0))


def fl(n: int) -> float:
    try:
        return float(n) + 1.5
    except OverflowError as e:
        print("fl", e)
        return 0.0


print(fl(5), fl(2 ** 2000))


def total(n: int) -> int:
    t = 1
    for i in range(1, n):
        try:
            if i % 7 == 0:
                raise KeyError(i)
            t *= i
        except KeyError as e:
            t += int(str(e))
    return t


print(total(10), total(40))


def digits(s: str) -> int:
    try:
        return int(s)
    except ValueError as e:
        print(e)
        return 0


print(digits("123456789012345678901234567890"), digits("12a"), digits("-9223372036854775808"), digits("9" * 5000))


def pw(a: int, b: int) -> int:
    try:
        return a ** b
    except ZeroDivisionError as e:
        print(e)
        return 0


print(pw(2, 100), pw(0, 3))
