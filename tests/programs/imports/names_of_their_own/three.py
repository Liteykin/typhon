hash = 1


def total(xs: list[int]) -> int:
    return max(sum(xs), len(xs))


def bump() -> int:
    global hash
    hash += 1
    return hash
