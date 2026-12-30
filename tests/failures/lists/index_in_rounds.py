"""The only thing that can go wrong in this loop is an index, far away from the end of the list."""


def total(xs: list[float], count: int, step: int) -> float:
    result = 0.0
    for i in range(count):
        result += xs[i * step % 99_999_999_977]
    return result


print(total([1.0, 2.0], 2, 1))
print(total([1.0, 2.0], 1_000, 1_000_000_007))
