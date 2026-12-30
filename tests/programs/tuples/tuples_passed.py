"""A tuple of any length where a function only wants to go over its items."""

from collections.abc import Iterable, Sequence


def total(sides: Iterable[float], n: int) -> float:
    result = 0.0
    for side in sides:
        result += side
    return result + total(sides, n - 1) if n > 0 else result


def all_of(*xs: float) -> float:
    return total(xs, 8)


def show(xs: Iterable[int], n: int) -> None:
    print(list(xs), len(list(xs)), sorted(xs), [x for x in xs], tuple(xs), 2 in xs)
    if n > 0:
        show(xs, n - 1)


def every(*xs: int) -> None:
    show(xs, 1)


def rest(xs: Sequence[str], n: int) -> list[str]:
    if n > 3:
        return rest(xs, n - 1)
    copy = list(xs)
    copy.append(str(len(xs)))
    return copy


print(all_of(1.0, 2.0, 3.0), all_of(5.0), all_of())
every(3, 2, 1)
every()
show((), 0)
show((4, 5), 0)
show([6], 2)
words: tuple[str, ...] = ("a", "b")
print(rest(words, 5), words, rest(("c",), 5), rest(["d"], 0))
