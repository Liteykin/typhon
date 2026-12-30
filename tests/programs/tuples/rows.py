"""`tuple[int, ...]`: tuples of any length as arguments, fields, keys and results."""

from collections.abc import Iterable, Sequence
from dataclasses import dataclass, field

COLORS: tuple[str, ...] = ("red", "green", "blue")
NOTHING: tuple[int, ...] = ()


@dataclass(frozen=True)
class Item:
    name: str
    tags: tuple[str, ...] = ()
    sizes: tuple[int, ...] = field(default=(1, 2))


def total(*xs: int) -> int:
    return sum(xs)


def show(*xs: int) -> tuple[int, ...]:
    print(xs, len(xs))
    return xs


def first(xs: tuple[int, ...], default: int = -1) -> int:
    return xs[0] if xs else default


def longest(xs: Sequence[str]) -> str:
    return max(xs, key=len)


def grow(xs: tuple[int, ...]) -> tuple[int, ...]:
    xs += (len(xs),)
    return xs


def spread(xs: tuple[int, ...]) -> int:
    a, b, *rest = xs
    print(a, b, rest)
    return total(*xs, 1, *rest)


def pick(xs: tuple[int, ...]) -> str:
    match xs:
        case ():
            return "none"
        case (x,):
            return f"one {x}"
        case (x, y):
            return f"two {x} {y}"
        case (x, *rest):
            return f"{x} and {rest}"


print(COLORS, NOTHING, COLORS[1], COLORS[-1], COLORS[1:], COLORS[::-1], len(COLORS))
print("red" in COLORS, "x" not in COLORS, COLORS.index("blue"), COLORS.count("red"))
print(show(), show(1), show(1, 2, 3), total(*[1, 2], 3))
print(first(()), first((5,)), first((7, 8)), first(tuple([3, 4])))
print(longest(COLORS), longest(("a", "bcd")), longest(["x"]))
print(grow(()), grow((1, 2)), grow(NOTHING + (3, 4, 5)))
print(spread((1, 2, 3, 4)))
print([pick(x) for x in [(), (1,), (1, 2), (1, 2, 3)]])
a: tuple[int, ...] = (1, 2, 3)
b = a
b += (4,)
print(a, b, a * 2, 2 * a, a + b, (0,) + a, a == (1, 2, 3), a != b, a < b, max(a), min(b), sorted(b, reverse=True))
c = tuple(x * x for x in range(5))
print(c, tuple("abc"), tuple({3: 1, 4: 2}), tuple(), list(c), set(c) == {0, 1, 4, 9, 16}, tuple((1, "a")))
d: dict[tuple[int, ...], str] = {(): "empty", (1,): "one"}
d[1, 2] = "two"
d[c] = "squares"
print(d, d[()], d[(1, 2)], d.get((5,)), c in d, (0, 1) in d)
s = {a, b, a}
print(len(s), a in s, (1, 2, 3) in s)
print(hash(a) == hash((1, 2, 3)), hash(()) == hash(NOTHING), hash(a), hash(()))
i = Item("x", ("a", "b"))
print(i, Item("y"), i == Item("x", ("a", "b")), len({i, Item("x", ("a", "b")), Item("z")}))
print(" ".join(COLORS), f"{COLORS} {a!r}", str(a), repr(NOTHING))
for n, color in enumerate(COLORS):
    print(n, color, end=";")
print()
for x, y in zip(a, COLORS):
    print(x, y, end=";")
print()
nested: tuple[tuple[int, ...], ...] = ((), (1,), (2, 3))
print(nested, nested[2][1], sum(len(x) for x in nested))
xs: list[tuple[int, ...]] = []
xs.append(())
xs.append((1, 2))
xs.append(a)
xs.sort()
print(xs, isinstance(a, tuple), isinstance(a, list), isinstance(xs, tuple), type(a).__name__)
print(any(a), all(a), a[:2] == (1, 2), tuple(xs), tuple(a), list(reversed(a)))
e: tuple[int, ...] = ()
print(e, len(e), not e, [*a, *c], (*a, 5), (*a, *c, 7), (1, *(2, "x"), 3.5), bool(a))
floats: tuple[float, ...] = (1.0, 2.5)
print(floats, sum(floats), floats + (3.0,))
opt: tuple[int | None, ...] = (1, None, 3)
print(opt, [x for x in opt if x is not None])


def words(*parts: str, sep: str = " ") -> str:
    return sep.join(parts)


print(words("a", "b"), words(*COLORS, sep="-"), words())
