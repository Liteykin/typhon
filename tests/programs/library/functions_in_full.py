"""`functools`: places left open, orders by a function, caches of every size, and total orders."""

import functools
import operator
from collections.abc import Callable
from functools import Placeholder as _, cache, cmp_to_key, lru_cache, partial, reduce, total_ordering, wraps


def said(of: Callable[[], object]) -> str:
    try:
        return repr(of())
    except (TypeError, ValueError, KeyError) as error:
        return f"{type(error).__name__}: {error}"


def one(a: int) -> str:
    return f"one {a}"


def two(a: int, b: str) -> str:
    return f"two {a} {b}"


def three(a: int, b: str, c: float) -> str:
    return f"three {a} {b} {c}"


print("== partial")
twice = partial(two, 2)
print(partial(one, 1)(), partial(two, 1)("b"), partial(two, 1, "b")(), partial(three, 1)("b", 2.5), partial(three, 1, "b")(2.5), partial(three, 1, "b", 2.5)())
for of_number in [partial(two, _, "b"), partial(three, _, "b", 2.5)]:
    print(of_number(1), end=" ")
for of_both in [partial(three, _, _, 2.5)]:
    print(of_both(1, "b"), end=" ")
for of_ends in [partial(three, _, "b")]:
    print(of_ends(1, 2.5), end=" ")
for of_text in [partial(three, 1, _, 2.5)]:
    print(of_text("b"))
print(said(lambda: partial(one, _)), repr(_))
print(twice("b"), list(map(partial(two, 5), "ab")))

print("== orders")


def by_length(a: str, b: str) -> int:
    return len(a) - len(b)


key = cmp_to_key(by_length)
short, long, other = key("a"), key("abc"), key("b")
print(sorted(["ccc", "a", "bb", "d"], key=key), max(["a", "bb"], key=key), min(["cc", "a", "b"], key=key), sorted(["a", "ccc", "bb"], key=key, reverse=True))
print(short < long, short > long, short <= long, short >= long, short <= other, short >= other, short == other, short != other, short == long, short.obj, long.obj)


print("== caches")
calls: list[str] = []


@cache
def zero_kept() -> int:
    calls.append("zero")
    return 7


@cache
def one_kept(a: int) -> int:
    calls.append(f"one {a}")
    return a * a


@cache
def two_kept(a: int, b: str) -> str:
    calls.append(f"two {a}{b}")
    return b * a


@cache
def three_kept(a: int, b: str, c: bool) -> str:
    calls.append(f"three {a}{b}{c}")
    return f"{a}{b}{c}"


@lru_cache
def zero_last() -> int:
    calls.append("zero last")
    return 8


@lru_cache(maxsize=2)
def one_last(a: int) -> int:
    calls.append(f"last {a}")
    if a < 0:
        raise ValueError(a)
    return -a


@lru_cache(maxsize=0)
def two_last(a: int, b: str) -> str:
    calls.append(f"never {a}{b}")
    return b * a


@lru_cache(maxsize=None)
def three_last(a: int, b: str, c: float) -> str:
    calls.append(f"always {a}{b}{c}")
    return f"{a}{b}{c}"


@lru_cache(maxsize=-5)
def fewer(a: int) -> int:
    return a


@lru_cache(maxsize=1)
def deep(a: int) -> int:
    """Asks itself."""
    return a if a < 2 else deep(a - 1) + deep(a - 2)


print(zero_kept(), zero_kept(), zero_kept.cache_info(), one_kept(3), one_kept(3), one_kept(4), one_kept.cache_info())
print(two_kept(2, "x"), two_kept(2, "x"), two_kept.cache_info(), three_kept(1, "a", True), three_kept(1, "a", True), three_kept(1, "a", False), three_kept.cache_info())
print(zero_last(), zero_last(), zero_last.cache_info(), three_last(1, "b", 0.5), three_last(1, "b", 0.5), three_last.cache_info())
print([one_last(a) for a in (1, 2, 1, 3, 2, 1, 1)], one_last.cache_info(), said(lambda: one_last(-1)), said(lambda: one_last(-1)), one_last.cache_info())
print(two_last(2, "y"), two_last(2, "y"), two_last.cache_info(), fewer(1), fewer(1), fewer.cache_info(), deep(12), deep.cache_info().hits > 0)
print(calls)
for clear in (zero_kept.cache_clear, one_kept.cache_clear, three_kept.cache_clear, one_last.cache_clear, three_last.cache_clear):
    clear()
info = one_last.cache_info()
print(zero_kept.cache_info(), one_kept.cache_info(), one_last.cache_info(), three_last.cache_info(), info.hits, info.misses, info.maxsize, info.currsize)
print(one_kept.__wrapped__(9), one_kept.cache_info(), one_kept(9), one_kept.cache_info())

print("== total orders")


@total_ordering
class Less:
    def __init__(self, value: int) -> None:
        self.value = value

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Less) and self.value == other.value

    def __lt__(self, other: "Less") -> bool:
        return self.value < other.value


@total_ordering
class LessOrSame:
    def __init__(self, value: int) -> None:
        self.value = value

    def __eq__(self, other: object) -> bool:
        return isinstance(other, LessOrSame) and self.value == other.value

    def __le__(self, other: "LessOrSame") -> bool:
        return self.value <= other.value


@total_ordering
class More:
    def __init__(self, value: int) -> None:
        self.value = value

    def __eq__(self, other: object) -> bool:
        return isinstance(other, More) and self.value == other.value

    def __gt__(self, other: "More") -> bool:
        return self.value > other.value


@total_ordering
class MoreOrSame:
    def __init__(self, value: int) -> None:
        self.value = value

    def __eq__(self, other: object) -> bool:
        return isinstance(other, MoreOrSame) and self.value == other.value

    def __ge__(self, other: "MoreOrSame") -> bool:
        return self.value >= other.value


for a, b in ((1, 2), (2, 2), (3, 2)):
    print(Less(a) < Less(b), Less(a) <= Less(b), Less(a) > Less(b), Less(a) >= Less(b), end=" | ")
    print(LessOrSame(a) < LessOrSame(b), LessOrSame(a) <= LessOrSame(b), LessOrSame(a) > LessOrSame(b), LessOrSame(a) >= LessOrSame(b), end=" | ")
    print(More(a) < More(b), More(a) <= More(b), More(a) > More(b), More(a) >= More(b), end=" | ")
    print(MoreOrSame(a) < MoreOrSame(b), MoreOrSame(a) <= MoreOrSame(b), MoreOrSame(a) > MoreOrSame(b), MoreOrSame(a) >= MoreOrSame(b))

print("== the rest")


@wraps(two)
def like_two(a: int, b: str) -> str:
    return two(a, b).upper()


print(like_two.__name__, like_two(1, "z"), functools.WRAPPER_ASSIGNMENTS, functools.WRAPPER_UPDATES)
print(reduce(operator.add, [1, 2, 3]), reduce(operator.add, [[1], [2]], [0]), reduce(lambda text, n: text + str(n), range(4), ""), said(lambda: reduce(operator.mul, list[int]())), reduce(max, [5]))
