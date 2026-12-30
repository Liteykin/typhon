"""Short lists and tuples that a function only makes to go over them."""

import sys

ONE = len(sys.argv)
STEPS = (-2 * ONE, -1, 1, 2)
LARGE = 2**62


def around(place: int) -> int:
    total = 0
    for step in STEPS:
        for scale, others in ((1, STEPS), (10, (3, 4, 5, ONE))):
            for other in others:
                total += place * step + scale * other
    return total


def grows(start: int) -> int:
    """Leaves the fast version of the function while the lists are in use."""
    total = start
    for step in (LARGE, 3, start, ONE):
        for part in (step, total, 5):
            total += part * 3
        total -= step
    return total


def one_after_the_other(count: int) -> list[int]:
    found: list[int] = []
    for i in range(count):
        pair = [i, i * 2, i * 3]
        pair[i % 3] = -i
        pair[1] += len(pair)
        found.append(sum(pair))
        for x in [i, *pair]:
            if x == 7:
                break
            found[-1] += x
    return found


def stops(numbers: tuple[int, int, int]) -> str:
    try:
        for number in (numbers[0], numbers[1], numbers[2]):
            if 100 // number > 60:
                return f"large {number}"
    except ZeroDivisionError as error:
        return str(error)
    return "none"


def mixed(x: float, is_wanted: bool) -> float:
    total = 0.0
    for factor, is_used, times in ((0.5, is_wanted, 2), (x, not is_wanted, ONE), (float("inf"), False, 1)):
        for flag in (is_used, is_wanted, True):
            if flag:
                total += factor * times if is_used else x
    return total


def index_of(place: int) -> int:
    values = [ONE * 5, 6, 7]
    return values[place]


def escapes(flag: bool) -> list[int]:
    kept = [ONE, 2, 3]
    if flag:
        return kept
    return [sum(kept)]


def deep(depth: int) -> int:
    total = 0
    for step in (depth, depth - 1, ONE):
        total += step
    return total if depth == 0 else total + deep(depth - 1)


def read_after_that(rounds: int) -> int:
    """The count needs more than 64 bits while the list is still read."""
    factors, count = [ONE, 2, 3], 2**59
    for _ in range(rounds):
        total = 0
        for i in range(len(factors)):
            total += factors[i] * (i + 1)
        print(total, end=" ")
        if count * 3 > 2**63 - 1:
            factors[1] = 1000
            count = 1
        else:
            count *= 3
    return count


def sums(x: int) -> int:
    longer = [x, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21]
    return sum(longer) + sum([x, x, x, x]) + sum([number * 2 for number in longer])


print(around(ONE), around(-7), around(LARGE))
print(read_after_that(6), sums(ONE), sums(2**62), sums(-(2**63)))
print(grows(1), grows(-LARGE), grows(LARGE * 4))
print(one_after_the_other(9))
print(stops((1, 2, 3)), stops((5, 0, 1)), stops((5, 6, 7)), stops((5, 6, ONE)))
print(mixed(1.5, True), mixed(2.5, False))
print([index_of(place) for place in (0, 1, 2, -1, -3)], escapes(True), escapes(False), deep(200))
try:
    print(index_of(3))
except IndexError as error:
    print(error)
