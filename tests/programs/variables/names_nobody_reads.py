"""`_` has values of several types in one function."""


def f() -> None:
    a, _ = ("x", 1)
    _, b = ("x", 1)
    for _ in range(3):
        pass
    print(a, b)
    for _, c in [(1.5, 2)]:
        print(c)


f()
_, y = (1, 2)
for _ in ["a"]:
    print(y)


def g(_: int, x: str) -> str:
    for _ in range(2):
        x += "!"
    return x


print(g(1, "a"), [0 for _ in range(3)], [[1 for _ in "ab"] for _ in range(2)])


def h() -> int:
    for _, _, z in [(1, "a", 2.5)]:
        print(z)
    for _ in range(3):
        pass
    try:
        _ = int("x")
    except ValueError as _:
        print("no")
    return 1


_ = h()
