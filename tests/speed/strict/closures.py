"""Functions that remember something, called in a hot loop without knowing which one it is."""

from collections.abc import Callable


def adder(n: int) -> Callable[[int], int]:
    def add(x: int) -> int:
        assert 0 <= x <= 1_000_000_000 and 0 <= n <= 1_000
        return x + n

    return add


def scaler(n: int) -> Callable[[int], int]:
    def scale(x: int) -> int:
        assert 0 <= x <= 1_000_000_000 and 0 <= n <= 1_000
        return x * n % 1_000_003

    return scale


def main() -> None:
    steps: list[Callable[[int], int]] = []
    for i in range(8):
        steps.append(scaler(i + 2) if i % 3 == 0 else adder(i))
    total = 0
    for i in range(2_000_000):
        x = i
        for step in steps:
            x = step(x)
        assert 0 <= x <= 1_000_000_000
        total += x
    print(total)


main()
