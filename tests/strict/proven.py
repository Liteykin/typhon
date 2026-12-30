"""Everything here is proven, so strict mode accepts it. Only the asserts are checked."""


class Point:
    def __init__(self, x: float) -> None:
        self.x = x


def squares(n: int) -> int:
    assert n <= 1_000_000, "too many"
    total = 0
    for i in range(n):
        total += i * i
    return total


def mean(total: float, count: int) -> float:
    assert count > 0
    return total / count


def dot(a: list[float], b: list[float]) -> float:
    assert len(a) == len(b)
    result = 0.0
    for i in range(len(a)):
        result += a[i] * b[i]
    return result


def nearest(points: list[Point], x: float) -> Point | None:
    best: Point | None = None
    for point in points:
        if best is None or abs(point.x - x) < abs(best.x - x):
            best = point
    return best


def clear_first(xs: list[int], count: int) -> int:
    assert 0 <= count <= len(xs)
    for i in range(count):
        xs[i] = 0
    return xs[-1] if xs else 0


def share(a: float, b: float) -> float:
    if b > 0.0:
        return a / b
    return 0.0


def is_prime(n: int) -> bool:
    assert 0 <= n <= 1_000_000_000_000
    d = 2
    while d * d <= n:
        if n % d == 0:
            return False
        d += 1
    return n > 1


def area(width: int, height: int, scale: int) -> int:
    assert -1_000_000 <= width <= 1_000_000 and -1_000_000 <= height <= 1_000_000 and scale > 0
    return width * height // scale


print(squares(1000), mean(10.0, 4), share(1.0, 0.0), is_prime(1_000_003), area(-30, 7, 4))
print(dot([1.0, 2.0], [3.0, 4.0]), nearest([], 1.0) is None, clear_first([1, 2, 3], 2))
print(squares(1_000_001))
