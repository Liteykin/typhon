"""A program can have its own `map` and `filter`, also below the function that calls them."""


def show() -> None:
    print(map(1, 2), filter(3))


def map(a: int, b: int) -> int:
    return a + b


filter = str
show()
