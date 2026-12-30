"""Tuples of a known length where one of any length or with wider types is wanted."""

from collections.abc import Callable, Iterable, Iterator, Sequence


def maybe(t: tuple[int, int] | None) -> tuple[int, ...] | None:
    return t


def wide(t: tuple[int, ...]) -> tuple[int | None, ...]:
    return t


def wide2(t: tuple[int, int]) -> tuple[int | None, ...]:
    return t


def opt(b: bool) -> tuple[str, ...] | None:
    return ("a",) if b else None


print(maybe((1, 2)), maybe(None), wide((1, 2, 3)), wide(()), wide2((4, 5)), opt(True), opt(False))
t = (1, 2)
rows = [(1, 2), (1, 2, 3), ()]
print(rows, t in rows, rows.index(t), rows.count(t), rows.index((1, 2, 3)))
d = {(1, 2): "a", (3,): "b"}
print(d[t], t in d, d.get((3,)), d)
rows.remove(t)
print(rows)


def apply(fs: tuple[Callable[[int], int], ...], x: int) -> int:
    for f in fs:
        x = f(x)
    return x


print(apply((lambda x: x + 1, lambda x: x * 2), 5), apply((abs,), -3), apply((), 7))


def variadic(first: str, *rest: str, sep: str = ",") -> str:
    if not rest:
        return first
    head, *tail = rest
    return first + sep + variadic(head, *tail, sep=sep)


print(variadic("a", "b", "c", sep="-"), variadic("x"))


def compose(*fs: Callable[[int], int]) -> Callable[[int], int]:
    def run(x: int) -> int:
        for f in fs:
            x = f(x)
        return x

    return run


print(compose(lambda x: x + 1, lambda x: x * 3)(2), compose()(9))


def gen(xs: tuple[int, ...]) -> Iterator[int]:
    for x in xs:
        yield x * 2


print(tuple(gen((1, 2, 3))), list(gen(())), sum(gen((4,))), tuple(sorted(gen((3, 1)))))


def seq(xs: Sequence[int]) -> int:
    return len(xs) + xs[0]


def it(xs: Iterable[int]) -> list[int]:
    return [x for x in xs]


def give(*xs: int) -> list[int]:
    return [seq(xs), *it(xs), *xs]


print(give(5, 6), seq(tuple([1, 2])), it(tuple([1, 2])))


def partition(xs: tuple[int, ...]) -> tuple[tuple[int, ...], tuple[int, ...]]:
    return tuple(x for x in xs if x % 2), tuple(x for x in xs if not x % 2)


odd, even = partition((1, 2, 3, 4))
print(odd, even, odd + even, *odd, *even)
big: tuple[int, ...] = (2**70 // 2**60, 5)
print(big, sum(big), max(big), min((3, 1, 2)), list(map(str, big)), tuple(map(str, big)), tuple(enumerate("ab")))
print(tuple(zip((1, 2), "ab")), tuple({1, 1}), tuple(range(4)), tuple(reversed((1, 2, 3))), tuple("héy"))
print(tuple(x for x in range(3)) == (0, 1, 2), (0, 1) == tuple(range(2)), tuple(range(2)) != (0, 1), () == tuple())
nan = float("inf")
print(
    (nan, 1.0) < tuple([1.0]),
    [1.5, 2.0] > [1.5],
    ["a", "b"] <= ["a", "b"],
    [(1, "a")] < [(1, "b")],
    [[]] < [[1]],
    [1] > [],
    [] < [(1, 2)],
)
state: tuple[int, ...] = ()
for i in range(3):
    state = state + (i,)
    if i:
        state = (*state, *state)
print(state)
while len(state) > 2:
    state = state[1:]
print(state, state * 0, -1 * state, not state, state and (9,), state or (1,))
total = 0
for a, b in ((1, 2), (3, 4)):
    total += a * b
print(total, [len(x) for x in ((1, 2), (3,))], [y for x in ((1, 2), (3,)) for y in x])
s: set[tuple[int, ...]] = set()
s.add(())
s.add((1,))
s.add(t)
s.discard((1,))
print(sorted(s), t in s, s == {(1, 2), ()})


class Dog:
    pass


class Cat(Dog):
    pass


def names(animals: tuple[Dog, ...]) -> int:
    return len(animals)


dogs: tuple[Cat, ...] = (Cat(), Cat())
print(names(dogs))
print([len(x) for x in ((1, 2), (3,))])
for x in (1, None, 2):
    print(x)
