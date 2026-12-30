"""`:=` in conditions, together with `is not None`, `and`, `or` and `not`."""


def first(numbers: list[int] | None, name: str | None) -> None:
    if (text := name) is not None:
        print(text + "!")
    if (found := numbers) is not None and found:
        print(found[0])
    while (word := name) is not None:
        print(word)
        name = None


def total(one: int | None, other: int | None) -> int:
    if not (one is None or other is None):
        return one + other
    if (either := one) or (either := other):
        return -either
    return 0


first([1], "b")
first(None, None)
print(total(1, 2), total(None, 1), total(None, None))
