value = 1
name = "helper"
max = 7


class TimeoutError(Exception):
    pass


def get() -> int:
    return value + max


def title() -> str:
    return name


def abs(x: int) -> int:
    return x


def wait(seconds: int) -> None:
    if seconds > 1:
        raise TimeoutError(f"{seconds} is too long")
    raise ConnectionError("lost")
