"""Tuples of a union whose parts have nothing in common are never equal."""


class K:
    pass


def pick(n: int) -> tuple[tuple[int, int], str] | tuple[int, int] | tuple[str, str] | tuple[list[int], int]:
    if n == 0:
        return ((1, 2), "n")
    if n == 1:
        return (7, 8)
    if n == 2:
        return ("a", "n")
    return ([1], 2)


def deep(n: int) -> tuple[tuple[list[int], int], int] | tuple[int, int] | tuple[K, int] | tuple[str, int]:
    if n == 0:
        return (([1], 2), 3)
    if n == 1:
        return (1, 3)
    if n == 2:
        return (k, 3)
    return ("a", 3)


k = K()
for a in range(4):
    print([pick(a) == pick(b) for b in range(4)], [deep(a) == deep(b) for b in range(4)])
    print([pick(a) != pick(b) for b in range(4)], [deep(a) != deep(b) for b in range(4)])
    print([[pick(a)] == [pick(b)] for b in range(4)], [[deep(a)] == [deep(b)] for b in range(4)])

