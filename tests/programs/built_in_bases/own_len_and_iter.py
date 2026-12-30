"""A list that says itself what is in it, and how much."""

from collections.abc import Iterator


class Bag(list[int]):
    def __len__(self) -> int:
        return 100

    def __iter__(self) -> Iterator[int]:
        yield 7
        yield 8
        yield 9

    def __bool__(self) -> bool:
        return False

    def __contains__(self, x: object) -> bool:
        return True


def two(b: Bag) -> int:
    try:
        x, y = b
        return x + y
    except ValueError as e:
        print(e)
        return 0


b = Bag([1, 2])
print(two(b))
x, y, z = b
print(x, y, z, *b, [*b], (*b, 1), {*b}, b, len(b), bool(b), 1 if b else 2, 55 in b, list(b), tuple(b), sorted(b), sum(b), max(b))
first, *rest = b
print(first, rest, [v for v in b], b[0], b[-1], b[:], b == [1, 2], list(reversed(b)), b + [3], b * 2)
xs = [0]
xs.extend(b)
xs += b
print(xs, ",".join(map(str, b)), list(zip(b, list(b))), dict(enumerate(b)), any(b), all(b), set(b))
match list(b):
    case [1, 2]:
        print("exactly")
    case [a, *more]:
        print("some", a, more)


def f(*items: int) -> int:
    return len(items)


print(f(*b))
