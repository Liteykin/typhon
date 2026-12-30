"""The traceback goes through a decorated function and through a lambda."""

from collections.abc import Callable


def twice(f: Callable[[int], int]) -> Callable[[int], int]:
    def wrapper(x: int) -> int:
        return f(f(x))

    return wrapper


@twice
def part(x: int) -> int:
    return 10 // x


def apply(f: Callable[[int], int], x: int) -> int:
    return f(x)


print(apply(part, 3))
print(apply(lambda x: part(x - 20), 20))
