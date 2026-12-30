"""Values of `Any` that are called, compared with tuples and looked for in lists."""

from typing import Any, NoReturn


def fails() -> NoReturn:
    raise ValueError("a")


def call(f: Any) -> None:
    try:
        f()
    except ValueError as error:
        print(error)


call(fails)


def eq(a: Any, b: tuple[int, int] | str) -> bool:
    return a == b


print(eq((1, 2), (1, 2)), eq("a", "a"), eq(None, "a"), eq(5, (1, 2)))


def among(xs: list[Any], x: int) -> bool:
    return x in xs


print(among([1, "a", None, (1, 2)], 1), among([(1, 2)], 1))
