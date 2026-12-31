"""A tuple or `None` inside of a tuple, where another one of the same union has a number."""


def pick(n: int) -> tuple[tuple[int, int] | None, int] | tuple[int, int]:
    if n == 2:
        return (None, 3)
    return ((1, 2), 3) if n == 0 else (1, 3)


for a in range(3):
    print([pick(a) == pick(b) for b in range(3)], [pick(a), pick(1)].count(pick(a)), pick(a) in [pick(0)])
