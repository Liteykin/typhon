from typing import Callable, Iterable, final
from collections import OrderedDict

def Blank[T]() -> T: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

def reduce[A, T](function: Callable[[A, T], A], iterable: Iterable[T], /, initial: A) -> A:
    result = initial
    for item in iterable:
        result = function(result, item)
    return result

def reduce[T](function: Callable[[T, T], T], iterable: Iterable[T], /) -> T:
    result: T = Blank()
    is_empty = True
    for item in iterable:
        result = item if is_empty else function(result, item)
        is_empty = False
    if is_empty:
        raise TypeError("reduce() of empty iterable with no initial value")
    return result

def _no_version(is_fine: bool) -> None:
    RefuseLater(is_fine, "passing a `bool` or another object of a class below to the version for a built-in class is not supported yet; add a version for its class")

WRAPPER_ASSIGNMENTS = ("__module__", "__name__", "__qualname__", "__doc__", "__annotate__", "__type_params__")
WRAPPER_UPDATES = ("__dict__",)

# It leaves a place open for a call.
@final
class _PlaceholderType:
    def __repr__(self) -> str:
        return "Placeholder"

Placeholder: _PlaceholderType = _PlaceholderType()

# Python looks at the values themselves. Here, the number of parameters picks the version.
def partial[A, R](func: Callable[[A], R], a: _PlaceholderType, /) -> Callable[[A], R]:
    raise TypeError("trailing Placeholders are not allowed")

def partial[A, B, R](func: Callable[[A, B], R], a: _PlaceholderType, b: B, /) -> Callable[[A], R]:
    return lambda a: func(a, b)

def partial[A, B, C, R](func: Callable[[A, B, C], R], a: _PlaceholderType, b: _PlaceholderType, c: C, /) -> Callable[[A, B], R]:
    return lambda a, b: func(a, b, c)

def partial[A, B, C, R](func: Callable[[A, B, C], R], a: _PlaceholderType, b: B, c: C, /) -> Callable[[A], R]:
    return lambda a: func(a, b, c)

def partial[A, B, C, R](func: Callable[[A, B, C], R], a: _PlaceholderType, b: B, /) -> Callable[[A, C], R]:
    return lambda a, c: func(a, b, c)

def partial[A, B, C, R](func: Callable[[A, B, C], R], a: A, b: _PlaceholderType, c: C, /) -> Callable[[B], R]:
    return lambda b: func(a, b, c)

def partial[A, R](func: Callable[[A], R], a: A, /) -> Callable[[], R]:
    return lambda: func(a)

def partial[A, B, R](func: Callable[[A, B], R], a: A, /) -> Callable[[B], R]:
    return lambda b: func(a, b)

def partial[A, B, R](func: Callable[[A, B], R], a: A, b: B, /) -> Callable[[], R]:
    return lambda: func(a, b)

def partial[A, B, C, R](func: Callable[[A, B, C], R], a: A, /) -> Callable[[B, C], R]:
    return lambda b, c: func(a, b, c)

def partial[A, B, C, R](func: Callable[[A, B, C], R], a: A, b: B, /) -> Callable[[C], R]:
    return lambda c: func(a, b, c)

def partial[A, B, C, R](func: Callable[[A, B, C], R], a: A, b: B, c: C, /) -> Callable[[], R]:
    return lambda: func(a, b, c)

@final
class _Key[T]:
    def __init__(self, mycmp: Callable[[T, T], int], obj: T) -> None:
        self._compare = mycmp
        self.obj = obj

    def __lt__(self, other: _Key[T]) -> bool:
        return self._compare(self.obj, other.obj) < 0

    def __gt__(self, other: _Key[T]) -> bool:
        return self._compare(self.obj, other.obj) > 0

    def __le__(self, other: _Key[T]) -> bool:
        return self._compare(self.obj, other.obj) <= 0

    def __ge__(self, other: _Key[T]) -> bool:
        return self._compare(self.obj, other.obj) >= 0

    def __eq__(self, other: object) -> bool:
        return isinstance(other, _Key) and self._compare(self.obj, other.obj) == 0

def cmp_to_key[T](mycmp: Callable[[T, T], int]) -> Callable[[T], _Key[T]]:
    return lambda obj: _Key(mycmp, obj)

@final
class _CacheInfo:
    def __init__(self, hits: int, misses: int, maxsize: int | None, currsize: int) -> None:
        self.hits = hits
        self.misses = misses
        self.maxsize = maxsize
        self.currsize = currsize

    def __repr__(self) -> str:
        sizes = f"maxsize={self.maxsize}, currsize={self.currsize}"
        return f"CacheInfo(hits={self.hits}, misses={self.misses}, {sizes})"

# What a function gave for each key: everything, or the last ones that somebody asked for.
class _Results[K, R]:
    def __init__(self) -> None:
        self._map: dict[K, R] = {}
        self._hits = 0
        self._misses = 0

    def cache_info(self) -> _CacheInfo:
        return _CacheInfo(self._hits, self._misses, None, len(self._map))

    def cache_clear(self) -> None:
        self._map.clear()
        self._hits = 0
        self._misses = 0

class _LastResults[K, R]:
    def __init__(self, maxsize: int | None, typed: bool) -> None:
        RefuseLater(not typed, "`lru_cache` with `typed=True` is not supported yet")
        self._map: OrderedDict[K, R] = OrderedDict()
        self._limit: int | None = maxsize if maxsize is None else max(maxsize, 0)
        self._hits = 0
        self._misses = 0

    def cache_info(self) -> _CacheInfo:
        return _CacheInfo(self._hits, self._misses, self._limit, len(self._map))

    def cache_clear(self) -> None:
        self._map.clear()
        self._hits = 0
        self._misses = 0

    def _has(self, key: K) -> bool:
        if key not in self._map:
            self._misses += 1
            return False
        self._hits += 1
        if self._limit is not None:
            self._map.move_to_end(key)
        return True

    def _keep(self, key: K, result: R) -> R:
        # The function can have called itself with the same.
        if self._limit != 0 and key not in self._map:
            if self._limit is not None and len(self._map) >= self._limit:
                self._map.popitem(last=False)
            self._map[key] = result
        return result

@final
class _Cached0[R](_Results[int, R]):
    def __init__(self, user_function: Callable[[], R]) -> None:
        super().__init__()
        self.__wrapped__ = user_function

    def __call__(self) -> R:
        if 0 in self._map:
            self._hits += 1
            return self._map[0]
        self._misses += 1
        result = self.__wrapped__()
        self._map[0] = result
        return result

@final
class _Cached1[A, R](_Results[A, R]):
    def __init__(self, user_function: Callable[[A], R]) -> None:
        super().__init__()
        self.__wrapped__ = user_function

    def __call__(self, a: A, /) -> R:
        if a in self._map:
            self._hits += 1
            return self._map[a]
        self._misses += 1
        result = self.__wrapped__(a)
        self._map[a] = result
        return result

@final
class _Cached2[A, B, R](_Results[tuple[A, B], R]):
    def __init__(self, user_function: Callable[[A, B], R]) -> None:
        super().__init__()
        self.__wrapped__ = user_function

    def __call__(self, a: A, b: B, /) -> R:
        key = (a, b)
        if key in self._map:
            self._hits += 1
            return self._map[key]
        self._misses += 1
        result = self.__wrapped__(a, b)
        self._map[key] = result
        return result

@final
class _Cached3[A, B, C, R](_Results[tuple[A, B, C], R]):
    def __init__(self, user_function: Callable[[A, B, C], R]) -> None:
        super().__init__()
        self.__wrapped__ = user_function

    def __call__(self, a: A, b: B, c: C, /) -> R:
        key = (a, b, c)
        if key in self._map:
            self._hits += 1
            return self._map[key]
        self._misses += 1
        result = self.__wrapped__(a, b, c)
        self._map[key] = result
        return result

@final
class _LastCached0[R](_LastResults[int, R]):
    def __init__(self, user_function: Callable[[], R], maxsize: int | None, typed: bool) -> None:
        super().__init__(maxsize, typed)
        self.__wrapped__ = user_function

    def __call__(self) -> R:
        return self._map[0] if self._has(0) else self._keep(0, self.__wrapped__())

@final
class _LastCached1[A, R](_LastResults[A, R]):
    def __init__(self, user_function: Callable[[A], R], maxsize: int | None, typed: bool) -> None:
        super().__init__(maxsize, typed)
        self.__wrapped__ = user_function

    def __call__(self, a: A, /) -> R:
        return self._map[a] if self._has(a) else self._keep(a, self.__wrapped__(a))

@final
class _LastCached2[A, B, R](_LastResults[tuple[A, B], R]):
    def __init__(self, user_function: Callable[[A, B], R], maxsize: int | None, typed: bool) -> None:
        super().__init__(maxsize, typed)
        self.__wrapped__ = user_function

    def __call__(self, a: A, b: B, /) -> R:
        key = (a, b)
        return self._map[key] if self._has(key) else self._keep(key, self.__wrapped__(a, b))

@final
class _LastCached3[A, B, C, R](_LastResults[tuple[A, B, C], R]):
    def __init__(self, user_function: Callable[[A, B, C], R], maxsize: int | None, typed: bool) -> None:
        super().__init__(maxsize, typed)
        self.__wrapped__ = user_function

    def __call__(self, a: A, b: B, c: C, /) -> R:
        key = (a, b, c)
        return self._map[key] if self._has(key) else self._keep(key, self.__wrapped__(a, b, c))

def cache[R](user_function: Callable[[], R], /) -> _Cached0[R]:
    return _Cached0(user_function)

def cache[A, R](user_function: Callable[[A], R], /) -> _Cached1[A, R]:
    return _Cached1(user_function)

def cache[A, B, R](user_function: Callable[[A, B], R], /) -> _Cached2[A, B, R]:
    return _Cached2(user_function)

def cache[A, B, C, R](user_function: Callable[[A, B, C], R], /) -> _Cached3[A, B, C, R]:
    return _Cached3(user_function)

# `@lru_cache(...)` above a function gives that function as the first argument.
def lru_cache[R](
    user_function: Callable[[], R], /, maxsize: int | None = 128, typed: bool = False
) -> _LastCached0[R]:
    return _LastCached0(user_function, maxsize, typed)

def lru_cache[A, R](
    user_function: Callable[[A], R], /, maxsize: int | None = 128, typed: bool = False
) -> _LastCached1[A, R]:
    return _LastCached1(user_function, maxsize, typed)

def lru_cache[A, B, R](
    user_function: Callable[[A, B], R], /, maxsize: int | None = 128, typed: bool = False
) -> _LastCached2[A, B, R]:
    return _LastCached2(user_function, maxsize, typed)

def lru_cache[A, B, C, R](
    user_function: Callable[[A, B, C], R], /, maxsize: int | None = 128, typed: bool = False
) -> _LastCached3[A, B, C, R]:
    return _LastCached3(user_function, maxsize, typed)

# What `@total_ordering` gives to a class, one by one.
def _gt_from_lt(self, other: Self) -> bool:
    return not self < other and self != other

def _le_from_lt(self, other: Self) -> bool:
    return self < other or self == other

def _ge_from_lt(self, other: Self) -> bool:
    return not self < other

def _ge_from_le(self, other: Self) -> bool:
    return not self <= other or self == other

def _lt_from_le(self, other: Self) -> bool:
    return self <= other and self != other

def _gt_from_le(self, other: Self) -> bool:
    return not self <= other

def _lt_from_gt(self, other: Self) -> bool:
    return not self > other and self != other

def _ge_from_gt(self, other: Self) -> bool:
    return self > other or self == other

def _le_from_gt(self, other: Self) -> bool:
    return not self > other

def _le_from_ge(self, other: Self) -> bool:
    return not self >= other or self == other

def _gt_from_ge(self, other: Self) -> bool:
    return self >= other and self != other

def _lt_from_ge(self, other: Self) -> bool:
    return not self >= other
