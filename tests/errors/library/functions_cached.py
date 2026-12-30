"""Wrong arguments for `cache`, `lru_cache`, `partial`, `reduce` and what they make."""

import functools
from functools import cache, lru_cache, partial, reduce, total_ordering


@cache
def first(items: list[int]) -> int:
    return items[0]


@lru_cache(maxsize="a")
def second(n: int) -> int:
    return n


@lru_cache(maxsize=3)
def third(n: int) -> int:
    return n


print(third("a"), third(), third.cache_infos())
print(partial(third, 1), partial(third, 1)())
print(reduce(lambda a, b: a + b, ["a", "b"], 0))


def shout(text: str) -> str:
    return text.upper()


def max_of(first: int, second: int) -> int:
    return max(first, second)


print(partial(shout, 1)(), partial(shout)(2))
print(partial(max_of, second=1)(5), functools.partial(max_of, second=1)(5))
