"""A generic function that asks what an `object` is before it looks at an item."""


def has[T](item: T, value: object) -> bool:
    return isinstance(value, tuple) and value[0] == item


def has_or_is[T](item: T, value: object) -> bool:
    if isinstance(value, tuple):
        return value[0] == item
    return value == item


print(has(1, (2, 3)), has(1, (1, 3)), has("a", ("a", 1)), has(1, 1))
print(has_or_is(1, (2, 3)), has_or_is(1, (1, 3)), has_or_is("a", "a"), has_or_is("a", (1, "a")))
