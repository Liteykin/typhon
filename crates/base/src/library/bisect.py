# Where something belongs in a list that is in order.
from typing import Callable, Sequence

def RefuseValue(allowed: bool, text: str) -> None: ...

def bisect_left[T](a: Sequence[T], x: T, lo: int = 0, hi: int | None = None) -> int:
    RefuseValue(lo >= 0, "lo cannot be negative")
    high = len(a) if hi is None or hi == -1 else hi
    while lo < high:
        middle = (lo + high) // 2
        if a[middle] < x:
            lo = middle + 1
        else:
            high = middle
    return lo

def bisect_left[T, K](a: Sequence[T], x: K, lo: int = 0, hi: int | None = None, *, key: Callable[[T], K]) -> int:
    RefuseValue(lo >= 0, "lo cannot be negative")
    high = len(a) if hi is None or hi == -1 else hi
    while lo < high:
        middle = (lo + high) // 2
        if key(a[middle]) < x:
            lo = middle + 1
        else:
            high = middle
    return lo

def bisect_right[T](a: Sequence[T], x: T, lo: int = 0, hi: int | None = None) -> int:
    RefuseValue(lo >= 0, "lo cannot be negative")
    high = len(a) if hi is None or hi == -1 else hi
    while lo < high:
        middle = (lo + high) // 2
        if x < a[middle]:
            high = middle
        else:
            lo = middle + 1
    return lo

def bisect_right[T, K](a: Sequence[T], x: K, lo: int = 0, hi: int | None = None, *, key: Callable[[T], K]) -> int:
    RefuseValue(lo >= 0, "lo cannot be negative")
    high = len(a) if hi is None or hi == -1 else hi
    while lo < high:
        middle = (lo + high) // 2
        if x < key(a[middle]):
            high = middle
        else:
            lo = middle + 1
    return lo

def bisect[T](a: Sequence[T], x: T, lo: int = 0, hi: int | None = None) -> int:
    return bisect_right(a, x, lo, hi)

def bisect[T, K](a: Sequence[T], x: K, lo: int = 0, hi: int | None = None, *, key: Callable[[T], K]) -> int:
    return bisect_right(a, x, lo, hi, key=key)

def insort_left[T](a: list[T], x: T, lo: int = 0, hi: int | None = None) -> None:
    a.insert(bisect_left(a, x, lo, hi), x)

def insort_left[T, K](a: list[T], x: T, lo: int = 0, hi: int | None = None, *, key: Callable[[T], K]) -> None:
    a.insert(bisect_left(a, key(x), lo, hi, key=key), x)

def insort_right[T](a: list[T], x: T, lo: int = 0, hi: int | None = None) -> None:
    a.insert(bisect_right(a, x, lo, hi), x)

def insort_right[T, K](a: list[T], x: T, lo: int = 0, hi: int | None = None, *, key: Callable[[T], K]) -> None:
    a.insert(bisect_right(a, key(x), lo, hi, key=key), x)

def insort[T](a: list[T], x: T, lo: int = 0, hi: int | None = None) -> None:
    insort_right(a, x, lo, hi)

def insort[T, K](a: list[T], x: T, lo: int = 0, hi: int | None = None, *, key: Callable[[T], K]) -> None:
    insort_right(a, x, lo, hi, key=key)
