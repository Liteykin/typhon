"""A tuple inside of a tuple, where another one of the same union has a number."""


def pick(n: int) -> tuple[tuple[int, int], str] | tuple[int, str]:
    return ((1, 2), "n") if n == 0 else (7, "n")


def is_one_and_one(value: tuple[int, tuple[int]] | tuple[int, ...]) -> bool:
    return value == (1, 1)


for a in range(2):
    print([pick(a) == pick(b) for b in range(2)], [pick(a) != pick(b) for b in range(2)])
print(is_one_and_one((1, (1,))), is_one_and_one((1, 1)), is_one_and_one((1, 1, 1)))
