"""`r.index(x)` for a number that the `range` skips."""


def find(r: range, x: int) -> int:
    return r.index(x)


print(find(range(0, 10, 2), 4))
print(find(range(0, 10, 2), 5))
