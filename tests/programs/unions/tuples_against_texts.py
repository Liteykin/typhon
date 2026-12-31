"""A tuple inside of a tuple, where another one of the same union has a text."""


def pick(n: int) -> tuple[int, str] | tuple[int, tuple[int]]:
    return (1, "a") if n == 0 else (1, (2,))


for a in range(2):
    print([pick(a) == pick(b) for b in range(2)], [pick(0)].count(pick(a)), pick(a) in [pick(1)])
