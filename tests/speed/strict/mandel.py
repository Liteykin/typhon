"""How fast each point of the Mandelbrot set escapes."""


def escape(x: float, y: float, limit: int) -> int:
    a = 0.0
    b = 0.0
    for i in range(limit):
        if a * a + b * b > 4.0:
            return i
        next = a * a - b * b + x
        b = 2.0 * a * b + y
        a = next
    return limit


def total(size: int, limit: int) -> int:
    assert size <= 1_000_000 and -1_000_000 <= limit <= 1_000_000
    result = 0
    for row in range(size):
        for column in range(size):
            result += escape(float(column) / float(size) * 3.0 - 2.0, float(row) / float(size) * 2.0 - 1.0, limit)
    return result


print(total(300, 200))
