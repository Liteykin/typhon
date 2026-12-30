"""One `try` with exceptions from `int` that are caught, and one from `/` that isn't."""


def f(x: float, y: int) -> float:
    try:
        return int(x) / y
    except OverflowError as e:
        print("over", e)
    except ValueError as e:
        print("value", e)
    return -1.0


print(f(1.5, 2), f(float("inf"), 1), f(float("nan"), 1))
print(f(3.0, 0))
