"""Counters whose additions are reached in more than one way."""


def never_inside(n: int) -> int:
    count = 0
    zero = 0
    while n != zero:
        count += 1
        if count > 300:
            return count
        inner = 0
        while inner > 0:
            count += 1
    return -1


def doubled(limit: int) -> int:
    count = 0
    rounds = 0
    while rounds < limit:
        rounds += 1
        more = count + 1
        if more + more < 0:
            count = more + more
        else:
            count = more
        if count > 50:
            return count
    return -count


def chosen(limit: int) -> int:
    count = 0
    for i in range(limit):
        more = count + 3
        count = more + more if i == 1_000 else more
        if count > 100:
            return i
    return -1


print(never_inside(4), doubled(1000), doubled(20), chosen(500), chosen(5))
