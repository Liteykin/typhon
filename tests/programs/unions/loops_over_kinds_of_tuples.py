"""Loops over a value that can be one of several tuples, some of them of the same length."""


class Named:
    def __init__(self, name: str) -> None:
        self.name = name

    def __str__(self) -> str:
        return self.name


def count(value: tuple[float, int] | tuple[int, int] | tuple[int, str, bool] | int) -> int:
    return len([part for part in value]) if isinstance(value, tuple) else 0


def parts(value: tuple[float, int] | tuple[int, int] | tuple[int, str, bool] | tuple[()] | tuple[str, ...]) -> list[str]:
    return [str(part) for part in value]


def known(value: tuple[int, int | None] | tuple[int, int] | tuple[str, int, int] | None) -> int:
    found = 0
    if value is not None:
        for part in value:
            found += part is not None
    return found


def texts(value: tuple[str, int] | tuple[list[int], int] | tuple[Named, int] | tuple[dict[str, int], float]) -> str:
    text = ""
    for part in value:
        text += f"{part} "
    return text


def first(value: tuple[bool, str] | tuple[int, str] | tuple[float, str] | tuple[str, str] | int) -> str:
    if isinstance(value, int):
        return "int"
    if isinstance(value[0], str):
        return "str " + value[0]
    return f"{value[0]} {[str(part) for part in value]}"


def total(value: tuple[float, int] | tuple[int, int] | tuple[int, str, bool] | str | None) -> str:
    if value is None or isinstance(value, str):
        return str(value)
    if len(value) == 3:
        return f"three {value}"
    found = 0.0
    for part in value:
        if isinstance(part, (int, float)):
            found += part
    return str(found)


print(count((0.5, 1)), count((1, 2)), count((1, "a", True)), count(1))
print(parts((0.5, 1)), parts((1, 2)), parts((1, "a", True)), parts(()), parts(("a", "b")))
print(known((0, None)), known((1, 2)), known(("a", 1, 2)), known(None))
print(texts(("a", 1)), texts(([1], 2)), texts((Named("x"), 3)), texts(({"a": 1}, 0.5)))
print(first((True, "a")), first((1, "b")), first((1.5, "c")), first(("x", "d")), first(3))
print(total((0.5, 1)), total((1, 2)), total((1, "a", True)), total("text"), total(None))
