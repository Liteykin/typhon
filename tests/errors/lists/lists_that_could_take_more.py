"""A list isn't one of more types, since somebody could put those into it."""


def widen(numbers: dict[str, int]) -> None:
    values: list[int | None] = list(numbers.values())
    pairs: list[tuple[str, int | None]] = list(numbers.items())
    keys: list[str | int] = list(numbers.keys())
    print(values, pairs, keys)
    others: list[int | None] = sorted(numbers.values())
    given = list(numbers.values())
    others = given
