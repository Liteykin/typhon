"""A whole number divided by zero, three calls deep."""


def ratio(a: int, b: int) -> int:
    print("dividing")
    return a // b


def middle(n: int, m: int) -> int:
    return ratio(n, n - m) + 1


print("start")
for m in [4, 5]:
    print(1, middle(5, m))
