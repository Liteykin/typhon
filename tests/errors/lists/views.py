"""Changes of a `Sequence` or `Mapping`, and what doesn't fit one."""

from collections.abc import Iterable, Mapping, Sequence


def f(xs: Sequence[int], names: Iterable[str], m: Mapping[str, int]) -> Sequence[int]:
    print(xs)
    xs.append(1)
    xs[0] = 2
    m["a"] = 1
    m.pop("a")
    ys = xs
    print(names[0], xs == [1])
    return xs


def g(xs: list[Sequence[int]]) -> None:
    pass


def h(xs: Iterable) -> None:
    pass


f({1, 2}, ["a"], {})
f([1], [1], {})
f("abc", "abc", {})
f([1], (c for c in "ab"), {})
f([1], ["a"], {"a": "b"})


def rest(a: int, *more: int, last: int) -> None:
    print(a, more)


rest(1, 2, 3)
rest(1, "a", last=2)
rest(a=1, more=3, last=2)


def two(a: int, b: str) -> None:
    pass


pair = [1, 2]
two(*pair)
two(*(1, 2))
two(*(1, "a", 3))
print(max(*pair))
t = (*pair, 1)
