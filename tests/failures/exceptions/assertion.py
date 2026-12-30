"""A failed `assert` in a function, with a text that has an accent."""


def check(n: int) -> int:
    assert n > 0, "n must be positive: é"
    return n


print(check(1))
print(check(0))
