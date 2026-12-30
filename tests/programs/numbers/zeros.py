"""0.0 and -0.0 are equal, so which of them comes out depends on the order."""


def lower(x: float, n: int) -> float:
    return min(x, abs(-0.0), (100 or n) % -0.5)


def not_above(x: float) -> float:
    return x if x < 0.0 else 0.0


def not_below(x: float) -> float:
    if x > 0.0:
        y = x
    else:
        y = 0.0
    return y


for n in range(3):
    zero = -0.0 * n
    print(lower(1.0, n), not_above(zero), not_below(zero), not_above(-zero), not_below(-zero))
    print(min(zero, 0.0), min(0.0, zero), max(zero, 0.0), max(0.0, zero), max(-0.0, zero), min(zero, -0.0))
