size_ = 3
max_ = 1


def max(a: int, b: int) -> str:
    return f"{a} {b}"


class Total:
    sum: int = 9


class TimeoutError(Exception):
    pass


def size(size: int) -> int:
    return size * size_


def sized(size: int, max: int) -> int:
    return size * max


def late() -> None:
    raise TimeoutError("late")


def adds(xs: list[int]) -> int:
    return sum(xs)


id = "id"
