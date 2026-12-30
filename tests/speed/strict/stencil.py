"""The mean of each item and its neighbours, over and over."""


def smooth(a: list[float], b: list[float]) -> None:
    assert len(a) == len(b)
    for i in range(1, len(a) - 1):
        b[i] = (a[i - 1] + a[i] + a[i + 1]) / 3.0


def run(size: int, rounds: int) -> float:
    assert size > 0
    a = [float(i % 10) for i in range(size)]
    b = a.copy()
    for _ in range(rounds):
        smooth(a, b)
        smooth(b, a)
    return a[size // 2]


print(run(10_000, 3_000))
