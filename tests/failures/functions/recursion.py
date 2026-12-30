"""A function that calls itself without an end."""


def down(n: int) -> int:
    if n < 0:
        return n
    return down(n + 1)


print("go")
down(0)
