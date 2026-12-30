"""Ranges that go down, going backwards over them, and lists or tuples or texts backwards."""


def show(n: int) -> None:
    print([x for x in reversed(range(n, 0, -2))], list(reversed(range(n, 0, -1))))
    for i, x in enumerate(range(3, n)):
        print(i, x, end=" ")
    for x, y in zip(range(4, n), range(n, 2, -1)):
        print(x, y, end=" ")
    for x in reversed(range(n, 1, -1)):
        print(x, end=" ")
    print()


show(9)


def back(xs: list[int] | tuple[int, ...]) -> list[int]:
    return [x for x in reversed(xs)]


print(back([1, 2]), back((3, 4)))


def back2(xs: list[int] | str) -> list[str]:
    return [str(x) for x in reversed(xs)]


print(back2([1, 2]), back2("ab"))
