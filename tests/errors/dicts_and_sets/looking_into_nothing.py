"""`in` for a list and for a dictionary that might be `None`."""


def has(numbers: list[int] | None, names: dict[str, int] | None) -> bool:
    return 1 in numbers or "a" in names
