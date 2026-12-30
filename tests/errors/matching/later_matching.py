"""Patterns with `**rest` and `|` that don't set the same names."""


def one(xs: list[int], key: str, d: dict[str, int]) -> int:
    match d:
        case {"a": 1, **rest}:
            return len(rest)
    match xs:
        case [1, x] | x:
            return 1
    return 0
