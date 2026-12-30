"""Sums over lists of every length, with numbers that only just fit, and with some that don't, in
every place where that can happen.
"""


def total(xs: list[int]) -> int:
    result = 0
    for x in xs:
        result += x
    return result


def from_start(xs: list[int], start: int) -> int:
    result = start
    for x in xs:
        result += x
    return result


def taken_away(xs: list[int], start: int) -> int:
    for x in xs:
        start -= x
    return start


def moved(xs: list[int], by: int) -> int:
    return sum(x + by for x in xs)


def between(xs: list[int], ys: list[int]) -> int:
    result = 0
    for i in range(min(len(xs), len(ys))):
        result += xs[i] - ys[i]
    return result


def bits(xs: list[int]) -> int:
    return sum(x & 7 ^ 5 for x in xs)


def larger(xs: list[int], than: int) -> int:
    return sum(x > than for x in xs)


def some(xs: list[int], than: int) -> int:
    return sum(x if x > than else -1 for x in xs)


def part(xs: list[int], low: int, high: int) -> int:
    result = 7
    for i in range(low, high):
        result += xs[i]
    return result * 2 + low


def rounds(xs: list[int], count: int) -> int:
    result = 0
    for i in range(count):
        xs[i % len(xs)] += 1
        result += total(xs)
        result += sum(xs)
    return result


def grown(xs: list[int]) -> list[int]:
    out: list[int] = []
    for i in range(3):
        out.append(sum(xs))
        out.append(i)
    return out


def with_last(xs: list[int]) -> tuple[int, int]:
    result, x = 0, -1
    for x in xs:
        result += x
    return result, x


numbers = [i * 7919 % 1009 - 500 for i in range(100)]
print([total(numbers[:n]) for n in range(100)])
print([from_start(numbers[:n], 10**9) for n in (0, 1, 15, 16, 17, 31, 32, 33, 48, 100)])
print([taken_away(numbers[:n], 5) for n in (0, 1, 15, 16, 17, 31, 32, 33, 48, 100)])
print([moved(numbers[:n], -3) for n in (0, 1, 15, 16, 17, 31, 32, 33, 48, 100)])
print([between(numbers[:n], numbers[n:]) for n in (0, 1, 15, 16, 17, 31, 32, 33, 48, 100)])
print(bits(numbers), larger(numbers, 100), some(numbers, 100), larger(numbers[:9], 0), some([], 1))
print([part(numbers, low, high) for low in (0, 1, 5) for high in (0, 4, 16, 17, 21, 40, 99)])
print(rounds(numbers, 50), grown(numbers), with_last(numbers), with_last([]))


# A function with a `try` stays on its own, so that each call starts with numbers of 64 bits again.
# Otherwise only the first sum here that doesn't fit would be one that finds that out.
def alone(kind: int, xs: list[int], by: int) -> str:
    try:
        if kind == 0:
            return str(total(xs))
        if kind == 1:
            return str(from_start(xs, by))
        if kind == 2:
            return str(taken_away(xs, by))
        if kind == 3:
            return str(moved(xs, by))
        if kind == 4:
            return str(some(xs, by))
        if kind == 5:
            return str(between(xs, xs[1:]))
        return f"{bits(xs)} {larger(xs, by)}"
    except IndexError:
        return "never"


MOST, LEAST = 9223372036854775807, -9223372036854775807 - 1
SPECIAL = [MOST, LEAST, 1 << 62, (1 << 62) - 1, -(1 << 62), -(1 << 62) - 1, 1 << 61, 1 << 58, -(1 << 59)]
for size in (16, 17, 32, 40):
    for place in (0, 1, 7, 15, size - 1):
        for value in SPECIAL:
            xs = [0] * size
            xs[place] = value
            print(size, place, *[alone(kind, xs, by) for kind in range(7) for by in (0, 1, -1, MOST, LEAST)])
for count in (1, 2, 3, 15, 16, 17, 33, 64, 100):
    for value in SPECIAL:
        print(count, *[alone(kind, [value] * count, by) for kind in range(7) for by in (0, value)])
        # The sum in the end fits, but not each one on the way.
        print(count, alone(0, [value] * count + [-1 - value] * count, 0), alone(0, [value, -1 - value] * count, 0))
