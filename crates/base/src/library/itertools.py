# What a loop goes over stands for itself in here: a function with an `Iterator` as a parameter
# becomes part of the loop over its result, and of the one that its argument is.
from builtins.functions import _Iterator
from typing import Callable, Collection, Iterable, Iterator, Literal, Sequence, final

def RefuseValue(allowed: bool, text: str) -> None: ...
def Blank[T]() -> T: ...

# `chain.from_iterable` is `_from_iterable`.
def chain[T](a: Iterator[T]) -> Iterator[T]:
    for item in a:
        yield item

def chain[T](a: Iterator[T], b: Iterator[T]) -> Iterator[T]:
    for item in a:
        yield item
    for item in b:
        yield item

def chain[T](a: Iterator[T], b: Iterator[T], c: Iterator[T]) -> Iterator[T]:
    for item in a:
        yield item
    for item in b:
        yield item
    for item in c:
        yield item

def chain[T](a: Iterator[T], b: Iterator[T], c: Iterator[T], d: Iterator[T]) -> Iterator[T]:
    for item in a:
        yield item
    for item in b:
        yield item
    for item in c:
        yield item
    for item in d:
        yield item

def chain[T](*iterables: Collection[T]) -> Iterator[T]:
    for items in iterables:
        for item in items:
            yield item

def chain[T](*iterables: _Iterator[T]) -> Iterator[T]:
    for items in iterables:
        for item in items:
            yield item

def islice[T](iterable: Iterator[T], stop: int | None) -> Iterator[T]:
    if stop is None:
        for item in iterable:
            yield item
        return
    RefuseValue(stop >= 0, "Stop argument for islice() must be None or an integer: 0 <= x <= sys.maxsize.")
    if stop > 0:
        place = 0
        for item in iterable:
            yield item
            place += 1
            if place >= stop:
                return

def islice[T](iterable: Iterator[T], start: int | None, stop: int | None, step: int | None = None) -> Iterator[T]:
    if stop is not None:
        RefuseValue(stop >= 0, "Stop argument for islice() must be None or an integer: 0 <= x <= sys.maxsize.")
    if start is not None:
        RefuseValue(start >= 0, "Indices for islice() must be None or an integer: 0 <= x <= sys.maxsize.")
    if step is not None:
        RefuseValue(step > 0, "Step for islice() must be a positive integer or None.")
    next = start or 0
    end = -1 if stop is None else stop
    if next > 0 or end != 0:
        place = 0
        for item in iterable:
            place += 1
            if place > next:
                yield item
                next += step or 1
                if next > end >= 0:
                    next = end
            if place >= next and place >= end >= 0:
                return

def takewhile[T, B](predicate: Callable[[T], B], iterable: Iterator[T]) -> Iterator[T]:
    for item in iterable:
        if not predicate(item):
            return
        yield item

def dropwhile[T, B](predicate: Callable[[T], B], iterable: Iterator[T]) -> Iterator[T]:
    is_over = False
    for item in iterable:
        if not is_over:
            if predicate(item):
                continue
            is_over = True
        yield item

def filterfalse[T](predicate: Literal[None], iterable: Iterator[T]) -> Iterator[T]:
    for item in iterable:
        if not item:
            yield item

def filterfalse[T, B](predicate: Callable[[T], B], iterable: Iterator[T]) -> Iterator[T]:
    for item in iterable:
        if not predicate(item):
            yield item

def compress[T, B](data: Iterator[T], selectors: Sequence[B]) -> Iterator[T]:
    place = 0
    for item in data:
        if place >= len(selectors):
            return
        if selectors[place]:
            yield item
        place += 1

def compress[T, B](data: _Iterator[T], selectors: _Iterator[B]) -> Iterator[T]:
    for item in data:
        for is_wanted in selectors:
            if is_wanted:
                yield item
            break
        else:
            return

def _from_iterable[T](iterable: Iterator[list[T]]) -> Iterator[T]:
    for items in iterable:
        for item in items:
            yield item

def _from_iterable(iterable: Iterator[str]) -> Iterator[str]:
    for items in iterable:
        for item in items:
            yield item

def _from_iterable[T](iterable: Iterator[set[T]]) -> Iterator[T]:
    for items in iterable:
        for item in items:
            yield item

def _from_iterable[T](iterable: Iterator[tuple[T, ...]]) -> Iterator[T]:
    for items in iterable:
        for item in items:
            yield item

def _from_iterable[T](iterable: Iterator[tuple[T, T]]) -> Iterator[T]:
    for items in iterable:
        for item in items:
            yield item

def _from_iterable[T](iterable: Iterator[tuple[T, T, T]]) -> Iterator[T]:
    for items in iterable:
        for item in items:
            yield item

def _from_iterable[T, V](iterable: Iterator[dict[T, V]]) -> Iterator[T]:
    for items in iterable:
        for item in items:
            yield item

def starmap[A, R](function: Callable[[A], R], iterable: Iterator[tuple[A]]) -> Iterator[R]:
    for (a,) in iterable:
        yield function(a)

def starmap[A, B, R](function: Callable[[A, B], R], iterable: Iterator[tuple[A, B]]) -> Iterator[R]:
    for a, b in iterable:
        yield function(a, b)

def starmap[A, B, C, R](function: Callable[[A, B, C], R], iterable: Iterator[tuple[A, B, C]]) -> Iterator[R]:
    for a, b, c in iterable:
        yield function(a, b, c)

def pairwise[T](iterable: Iterator[T]) -> Iterator[tuple[T, T]]:
    is_first = True
    last: T = Blank()
    for item in iterable:
        if not is_first:
            yield last, item
        is_first = False
        last = item

def batched[T](iterable: Iterator[T], n: int, *, strict: bool = False) -> Iterator[tuple[T, ...]]:
    RefuseValue(n >= 1, "n must be at least one")
    batch: list[T] = []
    for item in iterable:
        batch.append(item)
        if len(batch) == n:
            yield tuple(batch)
            batch.clear()
    if batch:
        RefuseValue(not strict, "batched(): incomplete batch")
        yield tuple(batch)

def accumulate[T](iterable: Iterator[T]) -> Iterator[T]:
    is_first = True
    total: T = Blank()
    for item in iterable:
        total = item if is_first else total + item
        is_first = False
        yield total

def accumulate[T](iterable: Iterator[T], func: Callable[[T, T], T]) -> Iterator[T]:
    is_first = True
    total: T = Blank()
    for item in iterable:
        total = item if is_first else func(total, item)
        is_first = False
        yield total

def accumulate[T](iterable: Iterator[T], *, initial: T) -> Iterator[T]:
    total = initial
    yield total
    for item in iterable:
        total = total + item
        yield total

def accumulate[T, A](iterable: Iterator[T], func: Callable[[A, T], A], *, initial: A) -> Iterator[A]:
    total = initial
    yield total
    for item in iterable:
        total = func(total, item)
        yield total

def zip_longest[A, B](a: Collection[A], b: Collection[B]) -> Iterator[tuple[A | None, B | None]]:
    place = 0
    while place < len(a) or place < len(b):
        yield a[place] if place < len(a) else None, b[place] if place < len(b) else None
        place += 1

def zip_longest[A, B, C](
    a: Collection[A], b: Collection[B], c: Collection[C]
) -> Iterator[tuple[A | None, B | None, C | None]]:
    place = 0
    while place < len(a) or place < len(b) or place < len(c):
        yield (
            a[place] if place < len(a) else None,
            b[place] if place < len(b) else None,
            c[place] if place < len(c) else None,
        )
        place += 1

def zip_longest[T, F](a: Collection[T], b: Collection[T], *, fillvalue: F) -> Iterator[tuple[T | F, T | F]]:
    place = 0
    while place < len(a) or place < len(b):
        yield a[place] if place < len(a) else fillvalue, b[place] if place < len(b) else fillvalue
        place += 1

def zip_longest[T, F](
    a: Collection[T], b: Collection[T], c: Collection[T], *, fillvalue: F
) -> Iterator[tuple[T | F, T | F, T | F]]:
    place = 0
    while place < len(a) or place < len(b) or place < len(c):
        yield (
            a[place] if place < len(a) else fillvalue,
            b[place] if place < len(b) else fillvalue,
            c[place] if place < len(c) else fillvalue,
        )
        place += 1

def zip_longest[T](*iterables: Collection[T]) -> Iterator[tuple[T | None, ...]]:
    place = 0
    while any([place < len(items) for items in iterables]):
        yield tuple([items[place] if place < len(items) else None for items in iterables])
        place += 1

def zip_longest[T, F](*iterables: Collection[T], fillvalue: F) -> Iterator[tuple[T | F, ...]]:
    place = 0
    while any([place < len(items) for items in iterables]):
        yield tuple([items[place] if place < len(items) else fillvalue for items in iterables])
        place += 1

def zip_longest[A, B](a: _Iterator[A], b: _Iterator[B]) -> Iterator[tuple[A | None, B | None]]:
    while True:
        x, y = _next(a), _next(b)
        if x is None and y is None:
            return
        yield None if x is None else x[0], None if y is None else y[0]

def zip_longest[A, B, C](
    a: _Iterator[A], b: _Iterator[B], c: _Iterator[C]
) -> Iterator[tuple[A | None, B | None, C | None]]:
    while True:
        x, y, z = _next(a), _next(b), _next(c)
        if x is None and y is None and z is None:
            return
        yield None if x is None else x[0], None if y is None else y[0], None if z is None else z[0]

def zip_longest[T, F](a: _Iterator[T], b: _Iterator[T], *, fillvalue: F) -> Iterator[tuple[T | F, T | F]]:
    while True:
        x, y = _next(a), _next(b)
        if x is None and y is None:
            return
        yield fillvalue if x is None else x[0], fillvalue if y is None else y[0]

def zip_longest[T, F](
    a: _Iterator[T], b: _Iterator[T], c: _Iterator[T], *, fillvalue: F
) -> Iterator[tuple[T | F, T | F, T | F]]:
    while True:
        x, y, z = _next(a), _next(b), _next(c)
        if x is None and y is None and z is None:
            return
        yield fillvalue if x is None else x[0], fillvalue if y is None else y[0], fillvalue if z is None else z[0]

def zip_longest[T](*iterables: _Iterator[T]) -> Iterator[tuple[T | None, ...]]:
    while True:
        row = [_next(items) for items in iterables]
        if all([item is None for item in row]):
            return
        yield tuple([None if item is None else item[0] for item in row])

def zip_longest[T, F](*iterables: _Iterator[T], fillvalue: F) -> Iterator[tuple[T | F, ...]]:
    while True:
        row = [_next(items) for items in iterables]
        if all([item is None for item in row]):
            return
        yield tuple([fillvalue if item is None else item[0] for item in row])

def _next[T](items: _Iterator[T]) -> tuple[T] | None:
    for item in items:
        return (item,)
    return None

# What follows looks at everything before the first round, as in Python.

def product[A](a: Iterable[A]) -> Iterator[tuple[A]]:
    for x in list(a):
        yield (x,)

def product[A, B](a: Iterable[A], b: Iterable[B]) -> Iterator[tuple[A, B]]:
    all_a, all_b = list(a), list(b)
    for x in all_a:
        for y in all_b:
            yield x, y

def product[A, B, C](a: Iterable[A], b: Iterable[B], c: Iterable[C]) -> Iterator[tuple[A, B, C]]:
    all_a, all_b, all_c = list(a), list(b), list(c)
    for x in all_a:
        for y in all_b:
            for z in all_c:
                yield x, y, z

def product[A, B, C, D](
    a: Iterable[A], b: Iterable[B], c: Iterable[C], d: Iterable[D]
) -> Iterator[tuple[A, B, C, D]]:
    all_a, all_b, all_c, all_d = list(a), list(b), list(c), list(d)
    for x in all_a:
        for y in all_b:
            for z in all_c:
                for w in all_d:
                    yield x, y, z, w

def product[T](*iterables: Iterable[T], repeat: int = 1) -> Iterator[tuple[T, ...]]:
    RefuseValue(repeat >= 0, "repeat argument cannot be negative")
    pools = [list(items) for items in iterables] * repeat
    if all(pools):
        places = [0] * len(pools)
        row = [pool[0] for pool in pools]
        at = 0
        while at >= 0:
            yield tuple(row)
            at = len(pools) - 1
            while at >= 0 and places[at] + 1 == len(pools[at]):
                places[at] = 0
                row[at] = pools[at][0]
                at -= 1
            if at >= 0:
                places[at] += 1
                row[at] = pools[at][places[at]]

def combinations[T](iterable: Iterable[T], r: Literal[2]) -> Iterator[tuple[T, T]]:
    pool = list(iterable)
    for i in range(len(pool)):
        for j in range(i + 1, len(pool)):
            yield pool[i], pool[j]

def combinations[T](iterable: Iterable[T], r: Literal[3]) -> Iterator[tuple[T, T, T]]:
    pool = list(iterable)
    for i in range(len(pool)):
        for j in range(i + 1, len(pool)):
            for k in range(j + 1, len(pool)):
                yield pool[i], pool[j], pool[k]

def combinations[T](iterable: Iterable[T], r: int) -> Iterator[tuple[T, ...]]:
    RefuseValue(r >= 0, "r must be non-negative")
    pool = list(iterable)
    if r <= len(pool):
        places = list(range(r))
        at = 0
        while at >= 0:
            yield tuple([pool[place] for place in places])
            at = r - 1
            while at >= 0 and places[at] == at + len(pool) - r:
                at -= 1
            if at >= 0:
                places[at] += 1
                for after in range(at + 1, r):
                    places[after] = places[after - 1] + 1

def combinations_with_replacement[T](iterable: Iterable[T], r: Literal[2]) -> Iterator[tuple[T, T]]:
    pool = list(iterable)
    for i in range(len(pool)):
        for j in range(i, len(pool)):
            yield pool[i], pool[j]

def combinations_with_replacement[T](iterable: Iterable[T], r: Literal[3]) -> Iterator[tuple[T, T, T]]:
    pool = list(iterable)
    for i in range(len(pool)):
        for j in range(i, len(pool)):
            for k in range(j, len(pool)):
                yield pool[i], pool[j], pool[k]

def combinations_with_replacement[T](iterable: Iterable[T], r: int) -> Iterator[tuple[T, ...]]:
    RefuseValue(r >= 0, "r must be non-negative")
    pool = list(iterable)
    if pool or r == 0:
        places = [0] * r
        at = 0
        while at >= 0:
            yield tuple([pool[place] for place in places])
            at = r - 1
            while at >= 0 and places[at] == len(pool) - 1:
                at -= 1
            if at >= 0:
                next = places[at] + 1
                for after in range(at, r):
                    places[after] = next

def permutations[T](iterable: Iterable[T], r: Literal[2]) -> Iterator[tuple[T, T]]:
    pool = list(iterable)
    for i in range(len(pool)):
        for j in range(len(pool)):
            if i != j:
                yield pool[i], pool[j]

def permutations[T](iterable: Iterable[T], r: Literal[3]) -> Iterator[tuple[T, T, T]]:
    pool = list(iterable)
    for i in range(len(pool)):
        for j in range(len(pool)):
            if i != j:
                for k in range(len(pool)):
                    if i != k and j != k:
                        yield pool[i], pool[j], pool[k]

def permutations[T](iterable: Iterable[T], r: int | None = None) -> Iterator[tuple[T, ...]]:
    pool = list(iterable)
    size = len(pool)
    count = size if r is None else r
    RefuseValue(count >= 0, "r must be non-negative")
    if count <= size:
        # The places that are taken, then the others in order. How often each place was changed
        # says where to go on.
        places = list(range(size))
        left = [size - at for at in range(count)]
        at = 0
        while at >= 0:
            yield tuple([pool[place] for place in places[:count]])
            at = count - 1
            while at >= 0:
                left[at] -= 1
                if left[at] > 0:
                    places[at], places[-left[at]] = places[-left[at]], places[at]
                    break
                places.append(places.pop(at))
                left[at] = size - at
                at -= 1

@final
class count[N: (int, float) = int]:
    def __init__(self, start: N = 0, step: N = 1) -> None:
        self._next = start
        self._step = step

    def __iter__(self) -> count[N]:
        return self

    def __next__(self) -> N:
        now = self._next
        self._next = now + self._step
        return now

@final
class repeat[T]:
    def __init__(self, object: T, times: int | None = None) -> None:
        self._object = object
        self._left: int = -1 if times is None else max(times, 0)

    def __iter__(self) -> repeat[T]:
        return self

    def __next__(self) -> T:
        if self._left == 0:
            raise StopIteration
        if self._left > 0:
            self._left -= 1
        return self._object

# The first time it goes over the list itself, which can still change.
class cycle[T]:
    def __init__(self, iterable: Collection[T]) -> None:
        self._items = iterable
        self._seen: list[T] = []
        self._place = 0
        self._is_first = True

    def __iter__(self) -> cycle[T]:
        return self

    def _step(self) -> bool:
        if self._place < len(self._items):
            self._seen.append(self._items[self._place])
            return True
        return False

    def __next__(self) -> T:
        if self._is_first:
            if self._step():
                self._place += 1
                return self._seen[self._place - 1]
            self._is_first = False
            self._place = 0
        if not self._seen:
            raise StopIteration
        if self._place == len(self._seen):
            self._place = 0
        self._place += 1
        return self._seen[self._place - 1]

def cycle[T](iterable: _Iterator[T]) -> cycle[T]:
    return _Cycle(iterable)

@final
class _Cycle[T](cycle[T]):
    def __init__(self, given: _Iterator[T]) -> None:
        super().__init__([])
        self._given = given

    def _step(self) -> bool:
        for item in self._given:
            self._seen.append(item)
            return True
        return False

def groupby[T](iterable: Collection[T]) -> _Groups[T, T]:
    return _Groups(iterable, lambda item: item)

def groupby[T, K](iterable: Collection[T], key: Callable[[T], K]) -> _Groups[T, K]:
    return _Groups(iterable, key)

def groupby[T](iterable: _Iterator[T]) -> _Groups[T, T]:
    return _GroupsOf(iterable, lambda item: item)

def groupby[T, K](iterable: _Iterator[T], key: Callable[[T], K]) -> _Groups[T, K]:
    return _GroupsOf(iterable, key)

# The last item that was looked at waits here until somebody takes it.
class _Groups[T, K]:
    def __init__(self, items: Collection[T], key: Callable[[T], K]) -> None:
        self._items = items
        self._key = key
        self._place = 0
        self._number = 0
        self._item: T = Blank()
        self._now: K = Blank()
        self._wanted: K = Blank()
        self._has_item = False

    def __iter__(self) -> _Groups[T, K]:
        return self

    def __next__(self) -> tuple[K, _Group[T, K]]:
        self._number += 1
        while not self._has_item or self._number > 1 and self._wanted == self._now:
            if not self._step():
                raise StopIteration
        self._wanted = self._now
        return self._now, _Group(self, self._now, self._number)

    def _step(self) -> bool:
        if self._place >= len(self._items):
            return False
        self._item = self._items[self._place]
        self._place += 1
        self._now = self._key(self._item)
        self._has_item = True
        return True

@final
class _GroupsOf[T, K](_Groups[T, K]):
    def __init__(self, given: _Iterator[T], key: Callable[[T], K]) -> None:
        super().__init__([], key)
        self._given = given

    def _step(self) -> bool:
        for item in self._given:
            self._item = item
            self._now = self._key(item)
            self._has_item = True
            return True
        return False

@final
class _Group[T, K]:
    def __init__(self, groups: _Groups[T, K], wanted: K, number: int) -> None:
        self._groups = groups
        self._wanted = wanted
        self._number = number

    def __iter__(self) -> _Group[T, K]:
        return self

    def __next__(self) -> T:
        groups = self._groups
        if groups._number != self._number or not groups._has_item and not groups._step():
            raise StopIteration
        if not self._wanted == groups._now:
            raise StopIteration
        groups._has_item = False
        return groups._item

# What several iterators get out of the same list. Each item is only taken once.
class _Source[T]:
    def __init__(self, items: list[T]) -> None:
        self._items = items
        self._taken: list[T] = []
        self._is_at_end = False

    def _has(self, place: int) -> bool:
        if place == len(self._taken) and not self._is_at_end:
            if place < len(self._items):
                self._taken.append(self._items[place])
            else:
                self._is_at_end = True
        return place < len(self._taken)

@final
class _SourceOf[T](_Source[T]):
    def __init__(self, given: _Iterator[T]) -> None:
        super().__init__([])
        self._given = given

    def _has(self, place: int) -> bool:
        if place == len(self._taken) and not self._is_at_end:
            self._is_at_end = True
            for item in self._given:
                self._taken.append(item)
                self._is_at_end = False
                break
        return place < len(self._taken)

@final
class _Tee[T]:
    def __init__(self, source: _Source[T]) -> None:
        self._source = source
        self._place = 0

    def __iter__(self) -> _Tee[T]:
        return self

    def __next__(self) -> T:
        if not self._source._has(self._place):
            raise StopIteration
        self._place += 1
        return self._source._taken[self._place - 1]

def tee[T](iterable: list[T], n: Literal[2] = 2) -> tuple[_Tee[T], _Tee[T]]:
    source = _Source(iterable)
    return _Tee(source), _Tee(source)

def tee[T](iterable: list[T], n: Literal[3]) -> tuple[_Tee[T], _Tee[T], _Tee[T]]:
    source = _Source(iterable)
    return _Tee(source), _Tee(source), _Tee(source)

def tee[T](iterable: list[T], n: int) -> tuple[_Tee[T], ...]:
    RefuseValue(n >= 0, "n must be >= 0")
    source = _Source(iterable)
    return tuple([_Tee(source) for _ in range(n)])

def tee[T](iterable: _Iterator[T], n: Literal[2] = 2) -> tuple[_Tee[T], _Tee[T]]:
    source = _SourceOf(iterable)
    return _Tee(source), _Tee(source)

def tee[T](iterable: _Iterator[T], n: Literal[3]) -> tuple[_Tee[T], _Tee[T], _Tee[T]]:
    source = _SourceOf(iterable)
    return _Tee(source), _Tee(source), _Tee(source)

def tee[T](iterable: _Iterator[T], n: int) -> tuple[_Tee[T], ...]:
    RefuseValue(n >= 0, "n must be >= 0")
    source = _SourceOf(iterable)
    return tuple([_Tee(source) for _ in range(n)])
