"""Sums in objects that are made for each row and change with each of its numbers."""


class Sums:
    def __init__(self) -> None:
        self.plain = 0.0
        self.weighted = 0.0


def best(rows: list[list[float]], weights: list[float]) -> float:
    most = 0.0
    for row in rows:
        own, others = Sums(), Sums()
        for value, weight in zip(row, weights):
            own.plain += value
            own.weighted += value * weight
            others.plain += weight
            others.weighted += own.plain * 0.5
        most = max(most, own.plain + own.weighted + others.plain + others.weighted)
    return most


def main() -> None:
    weights = [i * 0.25 for i in range(200)]
    rows = [[(i * j % 7) * 0.5 for i in range(200)] for j in range(100)]
    total = 0.0
    for _ in range(300):
        total += best(rows, weights)
    print(total)


main()
