"""`x[0]` where `x` is a tuple or a list, or a tuple or a dictionary."""


def first(x: tuple[int, str] | list[str] | tuple[float, ...]) -> str:
    return f"{x[0]} {x[-1]}"


print(first((1, "a")), first(["x", "y", "z"]), first((1.5, 2.5)))


def key(x: tuple[int, int] | dict[int, str]) -> int | str:
    return x[1]


print(key((3, 4)), key({1: "one"}))
