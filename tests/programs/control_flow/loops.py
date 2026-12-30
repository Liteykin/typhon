"""Loops in strange places. Each of these once confused the compiler."""


def dead_loop(x: float) -> int:
    for i in range(3):
        if 2.0:
            break
        never = 0
        while never:
            i += i
    return round(x)


print(dead_loop(2.5))


def both(limit: int) -> int:
    """Only the first part of the condition is tested again at the end of a round."""
    n = 0
    total = 0
    while n < limit and total * total < 5000 and (n % 7 != 6 or total % 2 == 0):
        n += 1
        if n % 3 == 0:
            continue
        total += n
    else:
        total = -total
    return total * 100 + n


for limit in range(0, 30, 3):
    print(limit, both(limit))
