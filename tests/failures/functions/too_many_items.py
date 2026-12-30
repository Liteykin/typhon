"""`add(*items)` with an item too many."""


def add(a: int, b: int) -> int:
    return a * 10 + b


def deep(parts: list[str]) -> int:
    return add(*[int(p) for p in parts])


print(deep(["1", "2"]))
print(deep("1 2 3".split()))
