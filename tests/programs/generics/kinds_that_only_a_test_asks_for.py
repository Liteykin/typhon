"""Functions for items of any type that only ask what they got, and that others call with their own."""

from collections.abc import Collection, Iterable, Sequence


def kind[T](values: Collection[T]) -> str:
    if isinstance(values, tuple):
        return "tuple"
    elif isinstance(values, dict):
        return "dict"
    elif isinstance(values, str):
        return "str"
    return "list" if isinstance(values, list) else "other"


def is_fixed[T](values: Iterable[T]) -> bool:
    if isinstance(values, tuple):
        answer = True
    else:
        answer = False
    return answer


def pairs[T](first: T, second: T) -> None:
    print(kind((first, second)), kind([first, second]), kind({first: second}))


def rows[T](all_rows: list[Sequence[T]]) -> None:
    for row in all_rows:
        if isinstance(row, tuple):
            print("a tuple of", len(row))
        else:
            print("something else with", len(row))


print(kind((1, 2)))
print(kind([1]), kind({"b": 2}), kind("AB"), kind({1, 2}), kind(()))
print(is_fixed((1, 2)), is_fixed([1, 2]), is_fixed("a"))
pairs(1, 2)
pairs("a", "b")
rows([(1, 2)])
rows([[1, 2, 3]])
