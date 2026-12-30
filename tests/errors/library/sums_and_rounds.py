"""Arguments that a built-in function doesn't take, or not yet."""


class A:
    pass


def show(xs: list[int | float], start: int | str, places: int, kind: type[A]) -> None:
    print(sum(xs, start))
    print(round(places, -1), round(5, places))
    print(hash(kind), hash(A))
    print(list(enumerate((x for x in xs), len(input()))))
    print(list(reversed(x for x in xs)))
    print(type(start), type(xs).__name__)


show([1], 1, 1, A)
