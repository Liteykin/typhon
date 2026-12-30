"""Helps."""
from math import pi, sqrt

print("helpers runs", __name__)
LIMIT = 10
calls = 0


def area(r: float) -> float:
    global calls
    calls += 1
    return pi * r * r


def hyp(a: float, b: float = 1.0) -> float:
    return sqrt(a * a + b * b)


def _hidden() -> int:
    return LIMIT


class Counter:
    start = 5

    def __init__(self, limit: int) -> None:
        self.count: int = Counter.start
        self.limit = limit

    def up(self, by: int = 1) -> int:
        self.count += by
        if self.count > LIMIT:
            raise ValueError(f"over {LIMIT}")
        return self.count


if __name__ == "__main__":
    print("never")
