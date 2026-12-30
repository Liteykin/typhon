"""Sums that leave 64 bits on their way, and a division by zero in the same kind of loop."""


def total(xs: list[int]) -> int:
    result = 0
    for x in xs:
        result += x
    return result


def some(xs: list[int], start: int) -> int:
    for x in xs:
        if x % 2 == 0:
            start += x
        else:
            start -= x * 3
    return start


def inv(xs: list[float]) -> float:
    s = 0.0
    for x in xs:
        s += 1.0 / x
    return s


def newton(n: float) -> float:
    g = n
    for _ in range(30):
        g = 0.5 * (g + n / g)
    return g


def many(limit: int) -> float:
    r = 0.0
    for n in range(1, limit):
        r += newton(float(n))
    return r


print(total([]), total([5]), total(list(range(1000))))
print(total([2**62, 2**62 - 1, -5]), total([2**62, 2**62, 2**62]), total([2**62, 2**62, -2**62]))
print(total([-2**63, -1]), total([2**63 - 1] * 100), total([2**63 - 1, -2**63] * 50))
print(some(list(range(-50, 57)), 2**62 - 10), some([2**60 // 3] * 9, 2**62), some([1, 2, 3], -2**63))
print(sum(list(range(77))), sum([2**62] * 4), sum([True, False, True]))
print(inv([1.0, 2.0, 4.0] * 7), many(100))
print(inv([1.0, 2.0, 0.0, 4.0]))
