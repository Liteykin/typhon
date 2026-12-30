"""Functions in loops and comprehensions, and parameters whose defaults come from around them."""

LIMIT = 3


def outer(number: int) -> int:
    low = 5

    def inner(a: int = low, b: int = number) -> int:
        return a + b

    return inner() * 100 + inner(1)


def with_globals() -> int:
    def inner(a: int = LIMIT, kind: type[Exception] = ValueError) -> int:
        return a + len(kind.__name__)

    return inner() * 100 + inner(1, KeyError)


def in_a_loop(limit: int) -> None:
    count = 0
    while (count := count + 1) < limit:

        def tell() -> str:
            return f"round {count}"

        print(tell())
    else:
        print("done after", count)


print(outer(1), with_globals())
in_a_loop(3)
rows = [[1, 2], [3]]
print([[(lambda: item * 2)() for item in row] for row in rows])
