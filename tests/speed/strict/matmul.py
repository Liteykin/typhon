"""Multiplies two matrices that are lists of lists."""


def matrix(size: int, seed: float) -> list[list[float]]:
    assert size <= 1_000_000_000
    return [[seed + float(row * column) for column in range(size)] for row in range(size)]


def multiply(a: list[list[float]], b: list[list[float]], size: int) -> list[list[float]]:
    assert len(a) == size and len(b) == size
    result = [[0.0] * size for _ in range(size)]
    for i in range(size):
        row = a[i]
        out = result[i]
        assert len(row) == size and len(out) == size
        for j in range(size):
            x = row[j]
            other = b[j]
            assert len(other) == size
            for k in range(size):
                out[k] += x * other[k]
    return result


def trace(m: list[list[float]]) -> float:
    total = 0.0
    for i in range(len(m)):
        row = m[i]
        assert i < len(row)
        total += row[i]
    return total


print(trace(multiply(matrix(300, 1.5), matrix(300, 2.5), 300)))
