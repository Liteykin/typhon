"""A number beyond 64 bits is shifted by a negative count."""


def move(n: int, by: int) -> int:
    return n * n << by


for by in [3, -3]:
    print(move(2**40, by))
