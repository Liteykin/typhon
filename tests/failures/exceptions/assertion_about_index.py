"""What this `assert` says is all that keeps the index inside of the list."""


def total(xs: list[float], count: int, step: int) -> float:
    result = 0.0
    for i in range(count):
        at = i * step % 99_999_999_977
        assert at < len(xs), "too far"
        result += xs[at]
    return result


print(total([1.0, 2.0], 2, 1))
print(total([1.0, 2.0], 1_000, 1_000_000_007))
