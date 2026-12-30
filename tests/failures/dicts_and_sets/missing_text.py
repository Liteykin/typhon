"""A text with an apostrophe that is no key of the dictionary."""

d = {"a": 1}


def f(k: str) -> int:
    return d[k]


print(f("a"))
print(f("b's"))
