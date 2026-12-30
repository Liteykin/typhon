"""Type parameters that are found from a value that can still be `None`, and generic functions that
are used for the first time with something that isn't a list.
"""

from collections.abc import Callable, Iterable, Mapping, Sequence


class Box[T]:
    def __init__(self, item: T) -> None:
        self.item = item


def first[T](xs: Iterable[T] | None, other: T) -> T:
    for x in xs or []:
        return x
    return other


def at[T](xs: Sequence[T] | None, place: int, other: T) -> T:
    return other if xs is None else xs[place]


def look_up[K, V](map: Mapping[K, V] | None, key: K, other: V) -> V:
    return map.get(key, other) if map is not None else other


def open_box[T](box: Box[T] | None, other: T) -> T:
    return box.item if box is not None else other


def apply[A, B](f: Callable[[A], B] | None, x: A, other: B) -> B:
    return other if f is None else f(x)


def text(n: int) -> str | None:
    return "xyz" if n > 0 else None


def numbers(n: int) -> list[int] | None:
    return [n, n + 1] if n > 0 else None


def ages(n: int) -> dict[str, float] | None:
    return {"a": 1.5} if n > 0 else None


def boxed(n: int) -> Box[str] | None:
    return Box("inside") if n > 0 else None


def double(n: int) -> str:
    return str(2 * n)


def chosen(n: int) -> Callable[[int], str] | None:
    return double if n > 0 else None


class Reader:
    def pick[T](self, xs: Sequence[T], skipped: Iterable[int] | None = None) -> T:
        return xs[0] if skipped is None else xs[len(list(skipped))]

    def only[T](self, xs: Sequence[T]) -> T:
        return head(xs)


reader = Reader()


def head[T](xs: Sequence[T]) -> T:
    return xs[0]


def through[T](xs: Sequence[T], skipped: Iterable[int] | None = None) -> T:
    return reader.pick(xs, skipped)


def through_name[T](xs: Sequence[T], skipped: Iterable[int] | None = None) -> T:
    return reader.pick(xs, skipped=skipped)


for n in (0, 1):
    print(first(numbers(n), 7), first(text(n), "-"), at(numbers(n), 1, 9), at(text(n), 2, "-"))
    print(look_up(ages(n), "a", 0.5), look_up(ages(n), "b", 0.25))
    print(open_box(boxed(n), "outside"), apply(chosen(n), 21, "nothing"))
    found = numbers(n)
    if found is not None:
        print(first(found, 0), at(found, 0, 0), head(found))
print(first(None, 5), first([3], 5), first("xy", "a"), first({4, 4}, 5), first([x * x for x in [3, 4]], 0))
print(open_box(None, 1), open_box(Box(2.5), 1.5), apply(None, 1, "b"), apply(lambda n: n + 0.5, 1, 0.0))
print(head(range(5)), reader.pick(range(3, 5)), reader.only(range(4, 5)), reader.only("text"))
print(through("abc"), through("abc", [1]), through_name((1, 2)), through_name((1, 2), {5}))


def shout(parts: Iterable[str] | None) -> str:
    return "nobody" if parts is None else "!".join(parts)


print(shout(text(0)), shout(text(1)), shout("ab"), shout(None), shout(["c", "d"]))
