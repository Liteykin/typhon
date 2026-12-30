"""`global` and `nonlocal` where they mean nothing, and types that are decided elsewhere."""

count = 1


def f() -> None:
    global never, count
    never = 5
    count: int = 2


def g() -> None:
    kept = 1

    def inner() -> None:
        nonlocal kept
        kept: int = 5

    inner()


x = 5
x = "a"
x: int = 1
y = None
y += 1
z: int | None = None
z += 1
s = {1}
s |= {"a"}
s &= [1]
