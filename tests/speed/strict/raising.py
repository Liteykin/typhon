"""An exception with a message that is made each time, and passes through some functions."""


def check(value: int) -> int:
    assert -1_000_000_000_000_000_000 <= value <= 1_000_000_000_000_000_000
    if value % 3 == 0:
        raise ValueError(f"bad value {value}")
    return value * 2


def middle(value: int) -> int:
    return check(value) + 1


def outer(value: int) -> int:
    assert value <= 1_000_000_000_000_000_000
    return middle(value + 1) - 1


total = 0
for i in range(1_000_000):
    try:
        total += outer(i)
    except ValueError as error:
        total += len(str(error))
print(total)
