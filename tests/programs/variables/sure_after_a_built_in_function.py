"""A variable that can be `None` isn't `None` after it got the result of a built-in function."""


def show(a: int, b: int, xs: list[int]) -> None:
    largest: int | None = None
    print(largest)
    largest = max(a, b)
    print(largest + 1)
    distance: int | None = abs(a)
    print(distance + 1)
    rounded: int | None = round(2.5)
    print(rounded + 1)
    total: int | None = sum(xs)
    print(total + 1)
    smallest: int | None = min(a, b, 7)
    print(smallest + 1)
    count: int | None = len(xs)
    print(count + 1)
    wide: float | None = max(1.5, float(a))
    print(wide + 1)


show(-1, 2, [1, 2, 3])
