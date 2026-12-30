"""Something empty leaves it to the other arguments what a type parameter is."""
from collections.abc import Collection, Iterable, Sequence


def first[T](items: Iterable[T], default: T) -> T:
    for item in items:
        return item
    return default


def last[T](default: T, items: Sequence[T]) -> T:
    return items[-1] if items else default


def both[T](left: Collection[T], right: Iterable[T]) -> list[T]:
    return [*left, *right]


print(first([], "none"), first((), 2.5), first(set[str](), "none"), first("", "none"))
print(last("none", []), last(None, ()), last((1, "a"), [(2, "b")]))
print(both([], ["a"]), both(["a"], []), both((), (1.5,)), both([], []), both({}, [None, 1]))
print(first([], first([], "inside")), first([], []))
