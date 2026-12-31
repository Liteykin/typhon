"""A `tuple[X, ...]` in an `object` is a tuple too, even if nothing else puts an `X` there."""


def show(value: object) -> str:
    if isinstance(value, tuple):
        return f"{len(value)} {[part for part in value]} {value}"
    return "no tuple"


def texts(count: int) -> tuple[str | None, ...]:
    return ("a", None, "b")[:count]


def pairs(count: int) -> tuple[tuple[float, bool], ...]:
    return ((0.5, True), (1.5, False))[:count]


def pick(count: int) -> tuple[tuple[float, bool], ...] | tuple[str | None, ...] | None:
    if count == 0:
        return None
    return texts(count) if count < 3 else pairs(count - 2)


print(show(texts(0)), "/", show(texts(2)), "/", show(pairs(1)))
for count in range(5):
    print(show(pick(count)))
