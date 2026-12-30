"""The product of two vectors."""


def dot(a: list[float], b: list[float]) -> float:
    assert len(a) == len(b)
    total = 0.0
    for i in range(len(a)):
        total += a[i] * b[i]
    return total


def run(size: int, rounds: int) -> float:
    assert size > 0
    a = [float(i) for i in range(size)]
    b = [float(size - i) for i in range(size)]
    total = 0.0
    for _ in range(rounds):
        total += dot(a, b)
        a[0] += 1.0
    return total


print(run(10_000, 5_000))
