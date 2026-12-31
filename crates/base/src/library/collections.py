from typing import Any, Callable, Iterable, Iterator, Protocol, Self, final
from heapq import nlargest
from sys import maxsize
from builtins.wrapped import UserString  # if named

def RefuseValue(allowed: bool, text: str) -> None: ...
def Blank[T]() -> T: ...
def Take[T](items: list[T], place: int) -> T: ...
def Put[T](items: list[T], place: int, item: T) -> None: ...
def RefuseLater(allowed: bool, text: str) -> None: ...
def Same[A, B](value: A) -> B: ...
def ObjectTwin[T](x: T) -> T: ...

# A ring: the items have the places from `_start` up to `_stop`, which are never counted from the
# beginning again. The length of the list is a power of two, so that `&` finds where a place is in
# it. Those without an item are blank. In a queue, each step only changes one of the two numbers,
# and both only go up. `_turns` counts what does something else, for the loops that must not see
# any change. `_room` is how many items there can be before something has to happen.
@final
class deque[T]:
    def __init__(self, iterable: Iterable[T] = (), maxlen: int | None = None) -> None:
        self._limit: int = maxsize
        if maxlen is not None:
            RefuseValue(maxlen >= 0, "maxlen must be non-negative")
            self._limit = maxlen
        self._items: list[T] = []
        self._start = 0
        self._stop = 0
        self._turns = 0
        self._room = 0
        for item in iterable:
            self.append(item)

    @property
    def maxlen(self) -> int | None:
        return None if self._limit == maxsize else self._limit

    # Returns whether there is any place for one more now.
    def _make_room(self, takes_first: bool) -> bool:
        if self._room == self._limit:
            if self._room == 0:
                return False
            # Not with `popleft` and `pop`: they look like they could fail here.
            if takes_first:
                place = self._start
                self._start += 1
            else:
                self._stop -= 1
                self._turns += 1
                place = self._stop
            Take(self._items, place & len(self._items) - 1)
            return True
        items = self._items
        size = len(items)
        blank: T = Blank()
        # Another list of this type would make every method count the owners of `_items`.
        for _ in range(max(size, 8)):
            items.append(blank)
        for place in range(self._start, self._stop):
            if place & size:
                Put(items, size + (place & size - 1), Take(items, place & size - 1))
        self._room = min(self._limit, len(items))
        return True

    def _at(self, index: int) -> int:
        size = self._stop - self._start
        if index < 0:
            index += size
        if index < 0 or index >= size:
            raise IndexError("deque index out of range")
        return self._start + index & len(self._items) - 1

    def append(self, item: T) -> None:
        if self._stop - self._start == self._room and not self._make_room(True):
            return
        Put(self._items, self._stop & len(self._items) - 1, item)
        self._stop += 1

    def appendleft(self, item: T) -> None:
        if self._stop - self._start == self._room and not self._make_room(False):
            return
        self._start -= 1
        self._turns += 1
        Put(self._items, self._start & len(self._items) - 1, item)

    def pop(self) -> T:
        if self._start == self._stop:
            raise IndexError("pop from an empty deque")
        self._stop -= 1
        self._turns += 1
        return Take(self._items, self._stop & len(self._items) - 1)

    def popleft(self) -> T:
        start = self._start
        if start == self._stop:
            raise IndexError("pop from an empty deque")
        self._start = start + 1
        return Take(self._items, start & len(self._items) - 1)

    def extend(self, iterable: Iterable[T]) -> None:
        for item in iterable:
            self.append(item)

    def extendleft(self, iterable: Iterable[T]) -> None:
        for item in iterable:
            self.appendleft(item)

    def clear(self) -> None:
        while self._start != self._stop:
            self.popleft()

    # Python lets go of the first item first.
    def __del__(self) -> None:
        self.clear()

    def copy(self) -> deque[T]:
        return deque(self, self.maxlen)

    def rotate(self, n: int = 1) -> None:
        size = self._stop - self._start
        if size < 2:
            return
        items = self._items
        last = len(items) - 1
        steps = n % size
        self._turns += 1
        # The way around the other end can be shorter.
        if steps <= size // 2:
            for _ in range(steps):
                self._start -= 1
                self._stop -= 1
                Put(items, self._start & last, Take(items, self._stop & last))
        else:
            for _ in range(size - steps):
                Put(items, self._stop & last, Take(items, self._start & last))
                self._start += 1
                self._stop += 1

    def reverse(self) -> None:
        for index in range(len(self) // 2):
            self[index], self[-1 - index] = self[-1 - index], self[index]

    def insert(self, index: int, item: T) -> None:
        if len(self) == self._limit:
            raise IndexError("deque already at its maximum size")
        if index >= len(self):
            self.append(item)
        elif index <= -len(self) or index == 0:
            self.appendleft(item)
        else:
            self.rotate(-index)
            if index < 0:
                self.append(item)
            else:
                self.appendleft(item)
            self.rotate(index)

    def count(self, item: T) -> int:
        count = 0
        for other in self:
            count += (other,) == (item,)
        return count

    def index(self, item: T, start: int = 0, stop: int = maxsize) -> int:
        if start < 0:
            start = max(start + len(self), 0)
        if stop < 0:
            stop += len(self)
        for index in range(start, min(stop, len(self))):
            if (self[index],) == (item,):
                return index
        raise ValueError("deque.index(x): x not in deque")

    def remove(self, item: T) -> None:
        for index in range(len(self)):
            if (self[index],) == (item,):
                del self[index]
                return
        raise ValueError("deque.remove(x): x not in deque")

    def __len__(self) -> int:
        return self._stop - self._start

    def __getitem__(self, index: int) -> T:
        return self._items[self._at(index)]

    def __setitem__(self, index: int, item: T) -> None:
        self._items[self._at(index)] = item

    def __delitem__(self, index: int) -> None:
        self._at(index)
        index %= len(self)
        self.rotate(-index)
        self.popleft()
        self.rotate(index)

    def __contains__(self, item: T) -> bool:
        for other in self:
            if (other,) == (item,):
                return True
        return False

    # Stops a loop over this if anything has changed since it began.
    def _stays(self, start: int, stop: int, turns: int) -> None:
        if self._start != start or self._stop != stop or self._turns != turns:
            raise RuntimeError("deque mutated during iteration")

    def __iter__(self) -> Iterator[T]:
        yield from self._each(self._start, self._stop, self._turns)

    def _kept_iter(self) -> Iterator[T]:
        return self._each(self._start, self._stop, self._turns)

    def _each(self, start: int, stop: int, turns: int) -> Iterator[T]:
        for place in range(start, stop):
            self._stays(start, stop, turns)
            yield self._items[place & len(self._items) - 1]
        self._stays(start, stop, turns)

    def __reversed__(self) -> Iterator[T]:
        yield from self._each_back(self._start, self._stop, self._turns)

    def _kept_reversed(self) -> Iterator[T]:
        return self._each_back(self._start, self._stop, self._turns)

    def _each_back(self, start: int, stop: int, turns: int) -> Iterator[T]:
        for place in range(stop - 1, start - 1, -1):
            self._stays(start, stop, turns)
            yield self._items[place & len(self._items) - 1]
        self._stays(start, stop, turns)

    def __repr__(self) -> str:
        return f"deque({list(self)!r})" if self._limit == maxsize else f"deque({list(self)!r}, maxlen={self._limit})"

    def __add__(self, other: deque[T]) -> deque[T]:
        both = self.copy()
        both.extend(other)
        return both

    def __iadd__(self, other: Iterable[T]) -> deque[T]:
        self.extend(other)
        return self

    def __mul__(self, times: int) -> deque[T]:
        return deque(list(self) * times, self.maxlen)

    def __rmul__(self, times: int) -> deque[T]:
        return self * times

    def __imul__(self, times: int) -> deque[T]:
        items = list(self)
        if times <= 0:
            self.clear()
        for _ in range(times - 1):
            self.extend(items)
        return self

    # How many items are the same at the start.
    def _agrees(self, other: deque[T]) -> int:
        for index in range(min(len(self), len(other))):
            if (self[index],) != (other[index],):
                return index
        return min(len(self), len(other))

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, deque) or len(self) != len(other):
            return False
        for index in range(len(self)):
            if (self[index],) != (other[index],):
                return False
        return True

    def __lt__(self, other: deque[T]) -> bool:
        index = self._agrees(other)
        if index == len(self) or index == len(other):
            return len(self) < len(other)
        return self[index] < other[index]

    def __le__(self, other: deque[T]) -> bool:
        index = self._agrees(other)
        if index == len(self) or index == len(other):
            return len(self) <= len(other)
        return self[index] <= other[index]

    def __gt__(self, other: deque[T]) -> bool:
        index = self._agrees(other)
        if index == len(self) or index == len(other):
            return len(self) > len(other)
        return self[index] > other[index]

    def __ge__(self, other: deque[T]) -> bool:
        index = self._agrees(other)
        if index == len(self) or index == len(other):
            return len(self) >= len(other)
        return self[index] >= other[index]

# What has a dictionary inside of it. A `Counter` takes the counts in there. As something to go
# over, it would only give its keys.
class _Mapped[K, V](Protocol):
    def _kept(self) -> dict[K, V]: ...

class _Inside(Protocol):
    def _kept(self) -> object: ...

def _refuse_counts() -> None:
    RefuseLater(False, "counts with other types than the `Counter` has are not supported yet")

# Classes around a dictionary. `_dict` is what `dict(...)` makes of one.
@final
class Counter[T]:
    def __init__(self, iterable: Iterable[T] = (), /) -> None:
        self._map: dict[T, int] = {}
        self.update(iterable)

    def update(self, counts: Counter[T], /) -> None:
        self.update(counts._map)

    def update(self, counts: dict[T, int], /) -> None:
        for item, count in counts.items():
            self._map[item] = self._map.get(item, 0) + count

    def update(self, counts: _Mapped[T, int], /) -> None:
        self.update(counts._kept())

    def update(self, counts: _Inside, /) -> None:
        _refuse_counts()

    def update[K, V](self, counts: dict[K, V], /) -> None:
        _refuse_counts()

    def update(self, iterable: Iterable[T] = (), /) -> None:
        for item in iterable:
            self._map[item] = self._map.get(item, 0) + 1

    def subtract(self, counts: Counter[T], /) -> None:
        self.subtract(counts._map)

    def subtract(self, counts: dict[T, int], /) -> None:
        for item, count in counts.items():
            self._map[item] = self._map.get(item, 0) - count

    def subtract(self, counts: _Mapped[T, int], /) -> None:
        self.subtract(counts._kept())

    def subtract(self, counts: _Inside, /) -> None:
        _refuse_counts()

    def subtract[K, V](self, counts: dict[K, V], /) -> None:
        _refuse_counts()

    def subtract(self, iterable: Iterable[T] = (), /) -> None:
        for item in iterable:
            self._map[item] = self._map.get(item, 0) - 1

    def most_common(self, n: int | None = None) -> list[tuple[T, int]]:
        if n is None:
            return sorted(self._map.items(), key=lambda pair: pair[1], reverse=True)
        return nlargest(n, self._map.items(), key=lambda pair: pair[1])

    def elements(self) -> Iterator[T]:
        for item, count in self._map.items():
            for _ in range(count):
                yield item

    def total(self) -> int:
        return sum(self._map.values())

    def _as_any(self) -> Any:
        return {key: value for key, value in self.items()}

    def _dict(self) -> dict[T, int]:
        return self._map.copy()

    def copy(self) -> Counter[T]:
        new: Counter[T] = Counter()
        new._map = self._map.copy()
        return new

    def clear(self) -> None:
        self._map.clear()

    def get(self, item: T, default: int, /) -> int:
        return self._map.get(item, default)

    def get(self, item: T, default: int | None = None, /) -> int | None:
        return self._map.get(item, default)

    def pop(self, item: T, /) -> int:
        return self._map.pop(item)

    def pop(self, item: T, default: int, /) -> int:
        return self._map.pop(item, default)

    def pop(self, item: T, default: int | None, /) -> int | None:
        return self._map.pop(item, default)

    def popitem(self) -> tuple[T, int]:
        return self._map.popitem()

    def setdefault(self, item: T, default: int, /) -> int:
        return self._map.setdefault(item, default)

    def keys(self) -> Iterator[T]:
        yield from self._map

    def values(self) -> Iterator[int]:
        yield from self._map.values()

    def items(self) -> Iterator[tuple[T, int]]:
        yield from self._map.items()

    def _kept(self) -> dict[T, int]:
        return self._map

    def __iter__(self) -> Iterator[T]:
        yield from self._map

    def __reversed__(self) -> Iterator[T]:
        yield from reversed(self._map)

    def __len__(self) -> int:
        return len(self._map)

    def __contains__(self, item: T) -> bool:
        return item in self._map

    def __getitem__(self, item: T) -> int:
        return self._map.get(item, 0)

    def __setitem__(self, item: T, count: int) -> None:
        self._map[item] = count

    def __delitem__(self, item: T) -> None:
        self._map.pop(item, 0)

    def __repr__(self) -> str:
        return f"Counter({dict(self.most_common())!r})" if self._map else "Counter()"

    def _keep_positive(self) -> Counter[T]:
        for item in [item for item, count in self._map.items() if count <= 0]:
            del self._map[item]
        return self

    def __pos__(self) -> Counter[T]:
        return self.copy()._keep_positive()

    def __neg__(self) -> Counter[T]:
        new: Counter[T] = Counter()
        new -= self
        return new

    def __iadd__(self, other: Counter[T]) -> Counter[T]:
        self.update(other)
        return self._keep_positive()

    def __isub__(self, other: Counter[T]) -> Counter[T]:
        self.subtract(other)
        return self._keep_positive()

    def __ior__(self, other: Counter[T]) -> Counter[T]:
        for item, count in other._map.items():
            if count > self[item]:
                self[item] = count
        return self._keep_positive()

    def __iand__(self, other: Counter[T]) -> Counter[T]:
        for item, count in self._map.items():
            if other[item] < count:
                self[item] = other[item]
        return self._keep_positive()

    def __ixor__(self, other: Counter[T]) -> Counter[T]:
        for item, count in other._map.items():
            self[item] = abs(self[item] - count)
        return self._keep_positive()

    def __add__(self, other: Counter[T]) -> Counter[T]:
        new = self.copy()
        new += other
        return new

    def __sub__(self, other: Counter[T]) -> Counter[T]:
        new = self.copy()
        new -= other
        return new

    def __or__(self, other: Counter[T]) -> Counter[T]:
        new = self.copy()
        new |= other
        return new

    def __and__(self, other: Counter[T]) -> Counter[T]:
        new = self.copy()
        new &= other
        return new

    def __xor__(self, other: Counter[T]) -> Counter[T]:
        new: Counter[T] = Counter()
        for item, count in self._map.items():
            new[item] = abs(count - other[item])
        for item, count in other._map.items():
            if item not in self:
                new[item] = abs(count)
        return new._keep_positive()

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Counter) and self._counted() == other._counted()

    # Zero is as good as no count at all.
    def _counted(self) -> dict[T, int]:
        if 0 in self._map.values():
            return {item: count for item, count in self._map.items() if count}
        return self._map

    def __le__(self, other: Counter[T]) -> bool:
        for item, count in self._map.items():
            if count > other[item]:
                return False
        for item, count in other._map.items():
            if self[item] > count:
                return False
        return True

    def __lt__(self, other: Counter[T]) -> bool:
        return self <= other and self != other

    def __ge__(self, other: Counter[T]) -> bool:
        return other <= self

    def __gt__(self, other: Counter[T]) -> bool:
        return other < self

def Counter[T](counts: Counter[T], /) -> Counter[T]:
    return counts.copy()

def Counter[T](counts: dict[T, int], /) -> Counter[T]:
    new: Counter[T] = Counter()
    new._map = counts.copy()
    return new

def Counter[T, V](counts: _Mapped[T, V], /) -> Counter[T]:
    new: Counter[T] = Counter()
    new.update(counts)
    return new

def Counter(**counts: int) -> Counter[str]:
    return Counter(counts)

# What `repr` writes for something that makes a value. A function has an address there. A name
# in here brings along what it stands for, so some are in capitals.
def _maker(name: str) -> str:
    if name in ("bool", "dict", "float", "int", "list", "set", "str", "tuple"):
        return f"<class '{name}'>"
    if name.upper() in ("COUNTER", "ORDEREDDICT", "DEFAULTDICT", "DEQUE"):
        return f"<class 'collections.{name}'>"
    RefuseLater(False, "the text of a `defaultdict` with a function of its own is not supported yet")
    return name

@final
class defaultdict[K, V]:
    def __init__(self, default_factory: Callable[[], V] | None = None, /) -> None:
        self.default_factory: Callable[[], V] | None = default_factory
        self._map: dict[K, V] = {}

    def __getitem__(self, key: K) -> V:
        make = self.default_factory
        if key in self._map or make is None:
            return self._map[key]
        value = make()
        self._map[key] = value
        return value

    def __setitem__(self, key: K, value: V) -> None:
        self._map[key] = value

    def __delitem__(self, key: K) -> None:
        del self._map[key]

    def update(self, items: defaultdict[K, V], /) -> None:
        self._map.update(items._map)

    def update(self, items: dict[K, V], /) -> None:
        self._map.update(items)

    def update(self, items: Iterable[tuple[K, V]], /) -> None:
        self._map.update(items)

    def _as_any(self) -> Any:
        return {key: value for key, value in self.items()}

    def _dict(self) -> dict[K, V]:
        return self._map.copy()

    def copy(self) -> defaultdict[K, V]:
        new: defaultdict[K, V] = defaultdict(self.default_factory)
        new._map = self._map.copy()
        return new

    def clear(self) -> None:
        self._map.clear()

    def get(self, key: K, default: V, /) -> V:
        return self._map.get(key, default)

    def get(self, key: K, default: V | None = None, /) -> V | None:
        return self._map.get(key, default)

    def pop(self, key: K, /) -> V:
        return self._map.pop(key)

    def pop(self, key: K, default: V, /) -> V:
        return self._map.pop(key, default)

    def pop(self, key: K, default: V | None, /) -> V | None:
        return self._map.pop(key, default)

    def popitem(self) -> tuple[K, V]:
        return self._map.popitem()

    def setdefault(self, key: K, default: V, /) -> V:
        return self._map.setdefault(key, default)

    def keys(self) -> Iterator[K]:
        yield from self._map

    def values(self) -> Iterator[V]:
        yield from self._map.values()

    def items(self) -> Iterator[tuple[K, V]]:
        yield from self._map.items()

    def _kept(self) -> dict[K, V]:
        return self._map

    def __iter__(self) -> Iterator[K]:
        yield from self._map

    def __reversed__(self) -> Iterator[K]:
        yield from reversed(self._map)

    def __len__(self) -> int:
        return len(self._map)

    def __contains__(self, key: K) -> bool:
        return key in self._map

    def __repr__(self) -> str:
        make = self.default_factory
        return f"defaultdict({'None' if make is None else _maker(make.__name__)}, {self._map!r})"

    def __eq__(self, other: object) -> bool:
        return isinstance(other, defaultdict) and self._map == other._entries()

    def _entries(self) -> dict[K, V]:
        return self._map

    def __or__(self, other: defaultdict[K, V]) -> defaultdict[K, V]:
        new = self.copy()
        new.update(other)
        return new

    def __ior__(self, other: defaultdict[K, V]) -> defaultdict[K, V]:
        self.update(other)
        return self

def defaultdict[K, V](default_factory: Callable[[], V] | None, items: dict[K, V], /) -> defaultdict[K, V]:
    new: defaultdict[K, V] = defaultdict(default_factory)
    new.update(items)
    return new

def defaultdict[K, V](default_factory: Callable[[], V] | None, items: defaultdict[K, V], /) -> defaultdict[K, V]:
    return defaultdict(default_factory, items._map)

def defaultdict[K, V](
    default_factory: Callable[[], V] | None, items: Iterable[tuple[K, V]], /
) -> defaultdict[K, V]:
    new: defaultdict[K, V] = defaultdict(default_factory)
    new.update(items)
    return new

def defaultdict[V](default_factory: Callable[[], V] | None, /, **items: V) -> defaultdict[str, V]:
    return defaultdict(default_factory, items)

# The entries are a chain, in which each one knows the places of those before and after it.
# Place 0 only holds the ends together. The free places are a chain as well, from `_free` on.
# `_state` counts the changes of the order.
@final
class OrderedDict[K, V]:
    def __init__(self, items: Iterable[tuple[K, V]] = (), /) -> None:
        key: K = Blank()
        value: V = Blank()
        self._places: dict[K, int] = {}
        self._keys: list[K] = [key]
        self._values: list[V] = [value]
        self._before = [0]
        self._after = [0]
        self._free = 0
        self._state = 0
        self.update(items)

    def _join(self, before: int, after: int) -> None:
        self._after[before] = after
        self._before[after] = before

    def __getitem__(self, key: K) -> V:
        return self._values[self._places[key]]

    def __setitem__(self, key: K, value: V) -> None:
        place = self._places.get(key, 0)
        if place != 0:
            self._values[place] = value
            return
        place = self._free
        if place == 0:
            place = len(self._keys)
            self._keys.append(key)
            self._values.append(value)
            self._before.append(0)
            self._after.append(0)
        else:
            self._free = self._after[place]
            Put(self._keys, place, key)
            Put(self._values, place, value)
        self._places[key] = place
        self._join(self._before[0], place)
        self._join(place, 0)
        self._state += 1

    def pop(self, key: K, /) -> V:
        place = self._places.pop(key)
        self._join(self._before[place], self._after[place])
        self._after[place] = self._free
        self._free = place
        self._state += 1
        Take(self._keys, place)
        return Take(self._values, place)

    def pop(self, key: K, default: V, /) -> V:
        return self.pop(key) if key in self._places else default

    def pop(self, key: K, default: V | None, /) -> V | None:
        return self.pop(key) if key in self._places else default

    def __delitem__(self, key: K) -> None:
        self.pop(key)

    def popitem(self, last: bool = True) -> tuple[K, V]:
        if not self._places:
            raise KeyError("dictionary is empty")
        key = self._keys[self._before[0] if last else self._after[0]]
        return key, self.pop(key)

    def move_to_end(self, key: K, last: bool = True) -> None:
        place = self._places[key]
        if place == (self._before[0] if last else self._after[0]):
            return
        self._join(self._before[place], self._after[place])
        before = self._before[0] if last else 0
        after = self._after[before]
        self._join(before, place)
        self._join(place, after)
        self._state += 1

    def update(self, items: OrderedDict[K, V], /) -> None:
        for key, value in items.items():
            self[key] = value

    def update(self, items: dict[K, V], /) -> None:
        for key, value in items.items():
            self[key] = value

    def update(self, items: Iterable[tuple[K, V]], /) -> None:
        for key, value in items:
            self[key] = value

    def _as_any(self) -> Any:
        return {key: value for key, value in self.items()}

    def _dict(self) -> dict[K, V]:
        return {self._keys[place]: self._values[place] for place in self._each(self._state)}

    def _kept(self) -> dict[K, V]:
        return self._dict()

    def copy(self) -> OrderedDict[K, V]:
        new: OrderedDict[K, V] = OrderedDict()
        new.update(self)
        return new

    def clear(self) -> None:
        while self._places:
            self.popitem(False)

    def __del__(self) -> None:
        self.clear()

    def get(self, key: K, default: V, /) -> V:
        place = self._places.get(key, 0)
        return default if place == 0 else self._values[place]

    def get(self, key: K, default: V | None = None, /) -> V | None:
        place = self._places.get(key, 0)
        return default if place == 0 else self._values[place]

    def setdefault(self, key: K, default: V, /) -> V:
        if key not in self._places:
            self[key] = default
        return self[key]

    def _each(self, state: int) -> Iterator[int]:
        place = self._after[0]
        while place != 0:
            if self._state != state:
                raise RuntimeError("OrderedDict mutated during iteration")
            after = self._after[place]
            yield place
            place = after

    def keys(self) -> Iterator[K]:
        for place in self._each(self._state):
            yield self._keys[place]

    def values(self) -> Iterator[V]:
        for place in self._each(self._state):
            yield self._values[place]

    def items(self) -> Iterator[tuple[K, V]]:
        for place in self._each(self._state):
            yield self._keys[place], self._values[place]

    def __iter__(self) -> Iterator[K]:
        for place in self._each(self._state):
            yield self._keys[place]

    def _kept_iter(self) -> Iterator[K]:
        return self._each_key(self._state)

    def _kept_reversed(self) -> Iterator[K]:
        return self._each_back(self._state)

    def _kept_keys(self) -> _OrderedKeys[K, V]:
        return _OrderedKeys(self)

    def _kept_values(self) -> _OrderedValues[K, V]:
        return _OrderedValues(self)

    def _kept_items(self) -> _OrderedItems[K, V]:
        return _OrderedItems(self)

    def _each_key(self, state: int) -> Iterator[K]:
        for place in self._each(state):
            yield self._keys[place]

    def _each_value(self, state: int) -> Iterator[V]:
        for place in self._each(state):
            yield self._values[place]

    def _each_entry(self, state: int) -> Iterator[tuple[K, V]]:
        for place in self._each(state):
            yield self._keys[place], self._values[place]

    def __reversed__(self) -> Iterator[K]:
        yield from self._each_back(self._state)

    def _each_back(self, state: int) -> Iterator[K]:
        place = self._before[0]
        while place != 0:
            if self._state != state:
                raise RuntimeError("OrderedDict mutated during iteration")
            before = self._before[place]
            yield self._keys[place]
            place = before

    def __len__(self) -> int:
        return len(self._places)

    def __contains__(self, key: K) -> bool:
        return key in self._places

    def __repr__(self) -> str:
        return f"OrderedDict({self._dict()!r})" if self._places else "OrderedDict()"

    def __eq__(self, other: object) -> bool:
        return (isinstance(other, OrderedDict) and self._in_order() == other._in_order()
                and self._dict() == other._dict())

    def _in_order(self) -> list[K]:
        return list(self)

    def __or__(self, other: OrderedDict[K, V]) -> OrderedDict[K, V]:
        new = self.copy()
        new.update(other)
        return new

    def __ior__(self, other: OrderedDict[K, V]) -> OrderedDict[K, V]:
        self.update(other)
        return self

def OrderedDict[K, V](items: OrderedDict[K, V], /) -> OrderedDict[K, V]:
    return items.copy()

def OrderedDict[K, V](items: dict[K, V], /) -> OrderedDict[K, V]:
    new: OrderedDict[K, V] = OrderedDict()
    new.update(items)
    return new

def OrderedDict[V](**items: V) -> OrderedDict[str, V]:
    return OrderedDict(items)

# What a class has whose base is one of the classes above: one of those as its only attribute, which
# stands for the object wherever the class has nothing of its own. The methods in here are for
# `super()`, for what only sees the object, and for what asks the methods of the class in Python too.
# What `keys`, `values` and `items` return, where a program keeps it.
@final
class _OrderedKeys[K, V]:
    def __init__(self, items: OrderedDict[K, V], /) -> None:
        self._items = items

    def __len__(self) -> int:
        return len(self._items)

    def __contains__(self, key: K) -> bool:
        return key in self._items

    def __iter__(self) -> Iterator[K]:
        yield from self._items

    def _kept_iter(self) -> Iterator[K]:
        return self._items._each_key(self._items._state)

    def __reversed__(self) -> Iterator[K]:
        yield from reversed(self._items)

    def __repr__(self) -> str:
        return f"odict_keys({list(self._items)})"

    def __eq__(self, other: set[K]) -> bool:
        return set(self._items) == other

    def __eq__(self, other: _OrderedKeys[K, V]) -> bool:
        return set(self._items) == set(other._items)

    def __and__(self, other: set[K]) -> set[K]:
        return set(self._items) & other

    def __and__(self, other: _OrderedKeys[K, V]) -> set[K]:
        return set(self._items) & set(other._items)

    def __or__(self, other: set[K]) -> set[K]:
        return set(self._items) | other

    def __or__(self, other: _OrderedKeys[K, V]) -> set[K]:
        return set(self._items) | set(other._items)

    def __sub__(self, other: set[K]) -> set[K]:
        return set(self._items) - other

    def __sub__(self, other: _OrderedKeys[K, V]) -> set[K]:
        return set(self._items) - set(other._items)

    def __xor__(self, other: set[K]) -> set[K]:
        return set(self._items) ^ other

    def __xor__(self, other: _OrderedKeys[K, V]) -> set[K]:
        return set(self._items) ^ set(other._items)

    def isdisjoint(self, other: Iterable[K], /) -> bool:
        return set(self._items).isdisjoint(other)

@final
class _OrderedValues[K, V]:
    def __init__(self, items: OrderedDict[K, V], /) -> None:
        self._items = items

    def __len__(self) -> int:
        return len(self._items)

    def __contains__(self, value: V) -> bool:
        return value in list(self._items.values())

    def __iter__(self) -> Iterator[V]:
        yield from self._items.values()

    def _kept_iter(self) -> Iterator[V]:
        return self._items._each_value(self._items._state)

    def __reversed__(self) -> Iterator[V]:
        for key in reversed(self._items):
            yield self._items[key]

    def __repr__(self) -> str:
        return f"odict_values({list(self._items.values())})"

@final
class _OrderedItems[K, V]:
    def __init__(self, items: OrderedDict[K, V], /) -> None:
        self._items = items

    def __len__(self) -> int:
        return len(self._items)

    def __contains__(self, item: tuple[K, V]) -> bool:
        return item[0] in self._items and self._items[item[0]] == item[1]

    def __iter__(self) -> Iterator[tuple[K, V]]:
        yield from self._items.items()

    def _kept_iter(self) -> Iterator[tuple[K, V]]:
        return self._items._each_entry(self._items._state)

    def __reversed__(self) -> Iterator[tuple[K, V]]:
        for key in reversed(self._items):
            yield key, self._items[key]

    def __repr__(self) -> str:
        return f"odict_items({list(self._items.items())})"

    def __eq__(self, other: _OrderedItems[K, V]) -> bool:
        return self._items._dict() == other._items._dict()

class _OrderedDict[K, V]:
    def __init__(self) -> None:
        self.__items__: OrderedDict[K, V] = OrderedDict()

    def __init__(self, items: OrderedDict[K, V], /) -> None:
        self.__items__: OrderedDict[K, V] = OrderedDict()
        self.update(items)

    def __init__(self, items: dict[K, V], /) -> None:
        self.__items__: OrderedDict[K, V] = OrderedDict()
        self.update(items)

    def __init__(self, items: Iterable[tuple[K, V]], /) -> None:
        self.__items__: OrderedDict[K, V] = OrderedDict()
        self.update(items)

    def __init__(self, /, **others: V) -> None:
        self.__items__: OrderedDict[K, V] = OrderedDict()
        more: dict[K, V] = Same(others)
        self.update(more)

    def __based_on(self) -> OrderedDict[K, V]:
        return self.__items__

    # What `copy` does with a new object.
    def _filled(self, other: Self) -> Self:
        for key in other.__items__:
            self[key] = other[key]
        return self

    def __repr__(self) -> str:
        return f"{type(self).__name__}({dict(self.__items__)!r})" if self.__items__ else f"{type(self).__name__}()"

    def __eq__(self, other: _OrderedDict[K, V]) -> bool:
        return self.__items__ == other.__items__

    def _in_order(self) -> list[K]:
        return self.__items__._in_order()

    def _dict(self) -> dict[K, V]:
        return self.__items__._dict()

    def _kept(self) -> dict[K, V]:
        return self.__items__._dict()

    def __len__(self) -> int:
        return len(self.__items__)

    def __contains__(self, item: K, /) -> bool:
        return item in self.__items__

    def __iter__(self) -> Iterator[K]:
        yield from self.__items__

    def _kept_iter(self) -> Iterator[K]:
        return self.__items__._kept_iter()

    def _kept_reversed(self) -> Iterator[K]:
        return self.__items__._kept_reversed()

    def _kept_keys(self) -> _OrderedKeys[K, V]:
        return _OrderedKeys(self.__items__)

    def _kept_values(self) -> _OrderedValues[K, V]:
        return _OrderedValues(self.__items__)

    def _kept_items(self) -> _OrderedItems[K, V]:
        return _OrderedItems(self.__items__)

    def __reversed__(self) -> Iterator[K]:
        yield from reversed(self.__items__)

    def __getitem__(self, index: K, /) -> V:
        if index in self.__items__:
            return self.__items__[index]
        return self.__missing__(index)

    def __missing__(self, key: K, /) -> V:
        raise KeyError(key)

    def __setitem__(self, index: K, value: V, /) -> None:
        self.__items__[index] = value

    def __delitem__(self, index: K, /) -> None:
        del self.__items__[index]

    # These ask the methods of the class, which can be others.
    def update(self, items: OrderedDict[K, V], /) -> None:
        for key, value in items.items():
            self[key] = value

    def update(self, items: dict[K, V], /) -> None:
        for key, value in items.items():
            self[key] = value

    def update(self, items: Iterable[tuple[K, V]], /) -> None:
        for key, value in items:
            self[key] = value

    def update(self, /, **others: V) -> None:
        more: dict[K, V] = Same(others)
        self.update(more)

    def setdefault(self, key: K, default: V, /) -> V:
        if key in self:
            return self[key]
        self[key] = default
        return default

    def __ior__(self, other: dict[K, V], /) -> Self:
        self.update(other)
        return self

class _defaultdict[K, V]:
    def __init__(self, default_factory: Callable[[], V] | None = None, /) -> None:
        self.__items__: defaultdict[K, V] = defaultdict(default_factory)

    def __init__(self, default_factory: Callable[[], V] | None, items: defaultdict[K, V], /) -> None:
        self.__items__: defaultdict[K, V] = defaultdict(default_factory, items)

    def __init__(self, default_factory: Callable[[], V] | None, items: dict[K, V], /) -> None:
        self.__items__: defaultdict[K, V] = defaultdict(default_factory, items)

    def __init__(self, default_factory: Callable[[], V] | None, items: Iterable[tuple[K, V]], /) -> None:
        self.__items__: defaultdict[K, V] = defaultdict(default_factory, items)

    def __based_on(self) -> defaultdict[K, V]:
        return self.__items__

    def __repr__(self) -> str:
        return type(self).__name__ + repr(self.__items__)[11:]

    def __eq__(self, other: _defaultdict[K, V]) -> bool:
        return self.__items__ == other.__items__

    def _entries(self) -> dict[K, V]:
        return self.__items__._entries()

    def __len__(self) -> int:
        return len(self.__items__)

    def __contains__(self, item: K, /) -> bool:
        return item in self.__items__

    def _kept(self) -> dict[K, V]:
        return self.__items__._map

    def _kept_iter(self) -> Iterator[K]:
        return iter(self.__items__._map)

    def __iter__(self) -> Iterator[K]:
        yield from self.__items__

    @property
    def default_factory(self) -> Callable[[], V] | None:
        return self.__items__.default_factory

    def __reversed__(self) -> Iterator[K]:
        yield from reversed(self.__items__)

    def __getitem__(self, index: K, /) -> V:
        if index in self.__items__:
            return self.__items__[index]
        return self.__missing__(index)

    def __missing__(self, key: K, /) -> V:
        make = self.default_factory
        if make is None:
            raise KeyError(key)
        value = make()
        self[key] = value
        return value

    def __setitem__(self, index: K, value: V, /) -> None:
        self.__items__[index] = value

    def __delitem__(self, index: K, /) -> None:
        del self.__items__[index]

class _Counter[T]:
    def __init__(self) -> None:
        self.__items__: Counter[T] = Counter()

    def __init__(self, counts: Counter[T], /) -> None:
        self.__items__: Counter[T] = Counter()
        self.update(counts)

    def __init__(self, counts: dict[T, int], /) -> None:
        self.__items__: Counter[T] = Counter()
        self.update(counts)

    def __init__(self, counts: _Mapped[T, int], /) -> None:
        self.__items__: Counter[T] = Counter()
        self.update(counts)

    def __init__(self, counts: _Inside, /) -> None:
        self.__items__: Counter[T] = Counter()
        _refuse_counts()

    def __init__(self, iterable: Iterable[T], /) -> None:
        self.__items__: Counter[T] = Counter()
        self.update(iterable)

    def __init__(self, /, **counts: int) -> None:
        self.__items__: Counter[T] = Counter()
        more: dict[T, int] = Same(counts)
        self.update(more)

    def __based_on(self) -> Counter[T]:
        return self.__items__

    def __repr__(self) -> str:
        return type(self).__name__ + repr(self.__items__)[7:]

    def __eq__(self, other: _Counter[T]) -> bool:
        return self.__items__ == other.__items__

    def _counted(self) -> dict[T, int]:
        return self.__items__._counted()

    def __lt__(self, other: _Counter[T]) -> bool:
        return self.__items__ < other.__items__

    def __gt__(self, other: _Counter[T]) -> bool:
        return self.__items__ > other.__items__

    def __le__(self, other: _Counter[T]) -> bool:
        return self.__items__ <= other.__items__

    def __ge__(self, other: _Counter[T]) -> bool:
        return self.__items__ >= other.__items__

    def __len__(self) -> int:
        return len(self.__items__)

    def __contains__(self, item: T, /) -> bool:
        return item in self.__items__

    def _kept(self) -> dict[T, int]:
        return self.__items__._map

    def _kept_iter(self) -> Iterator[T]:
        return iter(self.__items__._map)

    def __iter__(self) -> Iterator[T]:
        yield from self.__items__

    def __reversed__(self) -> Iterator[T]:
        yield from reversed(self.__items__)

    def __getitem__(self, index: T, /) -> int:
        if index in self.__items__:
            return self.__items__[index]
        return self.__missing__(index)

    def __missing__(self, key: T, /) -> int:
        return 0

    def __setitem__(self, index: T, value: int, /) -> None:
        self.__items__[index] = value

    def __delitem__(self, index: T, /) -> None:
        del self.__items__[index]

    # These ask the methods of the class, which can be others.
    def update(self, counts: Counter[T], /) -> None:
        self.update(dict(counts))

    def update(self, counts: dict[T, int], /) -> None:
        if not self:
            self.__items__.update(counts)
            return
        for item, count in counts.items():
            self[item] = count + self.__items__.get(item, 0)

    def update(self, counts: _Mapped[T, int], /) -> None:
        self.update(counts._kept())

    def update(self, counts: _Inside, /) -> None:
        _refuse_counts()

    def update[K, V](self, counts: dict[K, V], /) -> None:
        _refuse_counts()

    def update(self, iterable: Iterable[T], /) -> None:
        for item in iterable:
            self[item] = self.__items__.get(item, 0) + 1

    def subtract(self, counts: Counter[T], /) -> None:
        self.subtract(dict(counts))

    def subtract(self, counts: dict[T, int], /) -> None:
        for item, count in counts.items():
            self[item] = self.__items__.get(item, 0) - count

    def subtract(self, counts: _Mapped[T, int], /) -> None:
        self.subtract(counts._kept())

    def subtract(self, counts: _Inside, /) -> None:
        _refuse_counts()

    def subtract[K, V](self, counts: dict[K, V], /) -> None:
        _refuse_counts()

    def subtract(self, iterable: Iterable[T], /) -> None:
        for item in iterable:
            self[item] = self.__items__.get(item, 0) - 1

class _deque[T]:
    def __init__(self, iterable: Iterable[T] = (), maxlen: int | None = None) -> None:
        self.__items__: deque[T] = deque(iterable, maxlen)

    def __based_on(self) -> deque[T]:
        return self.__items__

    def __repr__(self) -> str:
        return type(self).__name__ + repr(self.__items__)[5:]

    def __eq__(self, other: _deque[T]) -> bool:
        return self.__items__ == other.__items__

    def __lt__(self, other: _deque[T]) -> bool:
        return self.__items__ < other.__items__

    def __gt__(self, other: _deque[T]) -> bool:
        return self.__items__ > other.__items__

    def __le__(self, other: _deque[T]) -> bool:
        return self.__items__ <= other.__items__

    def __ge__(self, other: _deque[T]) -> bool:
        return self.__items__ >= other.__items__

    def __len__(self) -> int:
        return len(self.__items__)

    def __contains__(self, item: T, /) -> bool:
        return item in self.__items__

    def __iter__(self) -> Iterator[T]:
        yield from self.__items__

    def _kept_iter(self) -> Iterator[T]:
        return self.__items__._kept_iter()

    def _kept_reversed(self) -> Iterator[T]:
        return self.__items__._kept_reversed()

    @property
    def maxlen(self) -> int | None:
        return self.__items__.maxlen

    def __reversed__(self) -> Iterator[T]:
        yield from reversed(self.__items__)

    def __getitem__(self, index: int, /) -> T:
        return self.__items__[index]

    def __setitem__(self, index: int, value: T, /) -> None:
        self.__items__[index] = value

    def __delitem__(self, index: int, /) -> None:
        del self.__items__[index]

    def __iadd__(self, other: Iterable[T], /) -> Self:
        self.__items__.extend(other)
        return self

# These have what they are about in `data`, and everything goes through the methods of the class.
class UserDict[K, V]:
    def __init__(self) -> None:
        self.data: dict[K, V] = {}

    def __init__(self, items: UserDict[K, V], /) -> None:
        self.data: dict[K, V] = {}
        self.update(items)

    def __init__(self, items: dict[K, V] | None, /) -> None:
        self.data: dict[K, V] = {}
        if items is not None:
            self.update(items)

    def __init__(self, items: Iterable[tuple[K, V]], /) -> None:
        self.data: dict[K, V] = {}
        self.update(items)

    def __init__(self, /, **others: V) -> None:
        self.data: dict[K, V] = {}
        more: dict[K, V] = Same(others)
        self.update(more)

    def __len__(self) -> int:
        return len(self.data)

    def __getitem__(self, key: K) -> V:
        if key in self.data:
            return self.data[key]
        return self.__missing__(key)

    def __missing__(self, key: K, /) -> V:
        raise KeyError(key)

    def __setitem__(self, key: K, item: V) -> None:
        self.data[key] = item

    def __delitem__(self, key: K) -> None:
        del self.data[key]

    def __iter__(self) -> Iterator[K]:
        yield from self.data

    def _kept(self) -> dict[K, V]:
        return {key: self[key] for key in self}

    def _kept_iter(self) -> Iterator[K]:
        return iter(self.data)

    def __contains__(self, key: K) -> bool:
        return key in self.data

    def __repr__(self) -> str:
        return repr(self.data)

    def __eq__(self, other: UserDict[K, V]) -> bool:
        return dict(self.items()) == dict(other.items())

    def __eq__(self, other: dict[K, V]) -> bool:
        return dict(self.items()) == other

    def __or__(self, other: UserDict[K, V]) -> UserDict[K, V]:
        return UserDict(self.data | other.data)

    def __or__(self, other: dict[K, V]) -> UserDict[K, V]:
        return UserDict(self.data | other)

    def __ior__(self, other: UserDict[K, V]) -> Self:
        self.data |= other.data
        return self

    def __ior__(self, other: dict[K, V]) -> Self:
        self.data |= other
        return self

    # Python copies the object without its items, and then sets each of them.
    def copy(self) -> Self:
        new = ObjectTwin(self)
        new.data = {}
        for key in self:
            new[key] = self[key]
        return new

    def get(self, key: K, default: V, /) -> V:
        return self[key] if key in self else default

    def get(self, key: K, default: V | None = None, /) -> V | None:
        return self[key] if key in self else default

    def keys(self) -> Iterator[K]:
        yield from self

    def values(self) -> Iterator[V]:
        for key in self:
            yield self[key]

    def items(self) -> Iterator[tuple[K, V]]:
        for key in self:
            yield key, self[key]

    def pop(self, key: K, /) -> V:
        value = self[key]
        del self[key]
        return value

    def pop(self, key: K, default: V, /) -> V:
        try:
            value = self[key]
        except KeyError:
            return default
        del self[key]
        return value

    def pop(self, key: K, default: V | None, /) -> V | None:
        try:
            value = self[key]
        except KeyError:
            return default
        del self[key]
        return value

    def popitem(self) -> tuple[K, V]:
        return self.data.popitem()

    def clear(self) -> None:
        try:
            while True:
                self.popitem()
        except KeyError:
            return

    def update(self, items: UserDict[K, V], /) -> None:
        for key in items:
            self[key] = items[key]

    def update(self, items: dict[K, V], /) -> None:
        for key, value in items.items():
            self[key] = value

    def update(self, items: Iterable[tuple[K, V]], /) -> None:
        for key, value in items:
            self[key] = value

    def update(self, /, **others: V) -> None:
        more: dict[K, V] = Same(others)
        self.update(more)

    def setdefault(self, key: K, default: V) -> V:
        try:
            return self[key]
        except KeyError:
            self[key] = default
        return default

def UserDict[K, V](items: UserDict[K, V], /) -> UserDict[K, V]:
    return UserDict(items.data)

def UserDict[K, V](items: dict[K, V], /) -> UserDict[K, V]:
    new: UserDict[K, V] = UserDict()
    new.data = items.copy()
    return new

def UserDict[K, V](items: Iterable[tuple[K, V]], /) -> UserDict[K, V]:
    return UserDict(dict(items))

def UserDict[V](**items: V) -> UserDict[str, V]:
    return UserDict(items)

class UserList[T]:
    def __init__(self, initlist: Iterable[T] = ()) -> None:
        self.data: list[T] = list(initlist)

    def __repr__(self) -> str:
        return repr(self.data)

    def __eq__(self, other: UserList[T]) -> bool:
        return self.data == other.data

    def __eq__(self, other: list[T]) -> bool:
        return self.data == other

    def __lt__(self, other: UserList[T]) -> bool:
        return self.data < other.data

    def __le__(self, other: UserList[T]) -> bool:
        return self.data <= other.data

    def __gt__(self, other: UserList[T]) -> bool:
        return self.data > other.data

    def __ge__(self, other: UserList[T]) -> bool:
        return self.data >= other.data

    def __contains__(self, item: T) -> bool:
        return item in self.data

    def __len__(self) -> int:
        return len(self.data)

    def __getitem__(self, i: int) -> T:
        return self.data[i]

    def __setitem__(self, i: int, item: T) -> None:
        self.data[i] = item

    def __delitem__(self, i: int) -> None:
        del self.data[i]

    def __iter__(self) -> Iterator[T]:
        i = 0
        try:
            while True:
                yield self[i]
                i += 1
        except IndexError:
            return

    def __reversed__(self) -> Iterator[T]:
        for i in reversed(range(len(self))):
            yield self[i]

    def __add__(self, other: UserList[T]) -> UserList[T]:
        return UserList(self.data + other.data)

    def __add__(self, other: list[T]) -> UserList[T]:
        return UserList(self.data + other)

    def __radd__(self, other: list[T]) -> UserList[T]:
        return UserList(other + self.data)

    def __iadd__(self, other: UserList[T]) -> Self:
        self.data += other.data
        return self

    def __iadd__(self, other: Iterable[T]) -> Self:
        self.data += other
        return self

    def __mul__(self, n: int) -> UserList[T]:
        return UserList(self.data * n)

    def __rmul__(self, n: int) -> UserList[T]:
        return UserList(self.data * n)

    def __imul__(self, n: int) -> Self:
        self.data *= n
        return self

    def append(self, item: T) -> None:
        self.data.append(item)

    def insert(self, i: int, item: T) -> None:
        self.data.insert(i, item)

    def pop(self, i: int = -1) -> T:
        return self.data.pop(i)

    def remove(self, item: T) -> None:
        self.data.remove(item)

    def clear(self) -> None:
        self.data.clear()

    def copy(self) -> UserList[T]:
        return UserList(self)

    def count(self, item: T) -> int:
        return self.data.count(item)

    def index(self, item: T, start: int = 0, stop: int = maxsize) -> int:
        return self.data.index(item, start, stop)

    def reverse(self) -> None:
        self.data.reverse()

    def sort(self, /, *, reverse: bool = False) -> None:
        self.data.sort(reverse=reverse)

    def extend(self, other: UserList[T]) -> None:
        self.data.extend(other.data)

    def extend(self, other: Iterable[T]) -> None:
        self.data.extend(other)

class ChainMap[K, V]:
    def __init__(self, *maps: dict[K, V]) -> None:
        self.maps: list[dict[K, V]] = list(maps) or [{}]

    def __missing__(self, key: K) -> V:
        raise KeyError(key)

    def __getitem__(self, key: K) -> V:
        for mapping in self.maps:
            if key in mapping:
                return mapping[key]
        return self.__missing__(key)

    def get(self, key: K, default: V) -> V:
        return self[key] if key in self else default

    def get(self, key: K, default: V | None = None) -> V | None:
        return self[key] if key in self else default

    # The keys of the last one come first, as they do in a dict that gets them from all.
    def _together(self) -> dict[K, V]:
        result: dict[K, V] = {}
        for mapping in reversed(self.maps):
            result.update(mapping)
        return result

    def __len__(self) -> int:
        return len(self._together())

    def __iter__(self) -> Iterator[K]:
        return iter(self._together())

    def __contains__(self, key: object) -> bool:
        return any(key in mapping for mapping in self.maps)

    def __bool__(self) -> bool:
        return any(self.maps)

    def __repr__(self) -> str:
        return f"{type(self).__name__}({', '.join([repr(mapping) for mapping in self.maps])})"

    def __eq__(self, other: ChainMap[K, V]) -> bool:
        return self._together() == other._together()

    def __eq__(self, other: dict[K, V]) -> bool:
        return self._together() == other

    @staticmethod
    def fromkeys(iterable: Iterable[K], value: V, /) -> ChainMap[K, V]:
        return ChainMap(dict.fromkeys(iterable, value))

    def copy(self) -> ChainMap[K, V]:
        return ChainMap(self.maps[0].copy(), *self.maps[1:])

    def __copy__(self) -> ChainMap[K, V]:
        return self.copy()

    def new_child(self, m: dict[K, V] | None = None) -> ChainMap[K, V]:
        first: dict[K, V] = {} if m is None else m
        return ChainMap(first, *self.maps)

    @property
    def parents(self) -> ChainMap[K, V]:
        return ChainMap(*self.maps[1:])

    def __setitem__(self, key: K, value: V) -> None:
        self.maps[0][key] = value

    def __delitem__(self, key: K) -> None:
        if key not in self.maps[0]:
            raise KeyError(f"Key not found in the first mapping: {key!r}")
        del self.maps[0][key]

    def popitem(self) -> tuple[K, V]:
        if not self.maps[0]:
            raise KeyError("No keys found in the first mapping.")
        return self.maps[0].popitem()

    def pop(self, key: K) -> V:
        if key not in self.maps[0]:
            raise KeyError(f"Key not found in the first mapping: {key!r}")
        return self.maps[0].pop(key)

    def pop(self, key: K, default: V, /) -> V:
        return self.maps[0].pop(key, default)

    def clear(self) -> None:
        self.maps[0].clear()

    def setdefault(self, key: K, default: V) -> V:
        if key not in self:
            self[key] = default
        return self[key]

    def update(self, other: dict[K, V], /) -> None:
        self.maps[0].update(other)

    def update(self, other: Iterable[tuple[K, V]] = (), /) -> None:
        self.maps[0].update(other)

    def update(self, /, **others: V) -> None:
        more: dict[K, V] = Same(others)
        self.maps[0].update(more)

    def keys(self) -> _ChainView[K, V, K]:
        return _ChainView(self, "KeysView", lambda together: list(together))

    def values(self) -> _ChainView[K, V, V]:
        return _ChainView(self, "ValuesView", lambda together: list(together.values()))

    def items(self) -> _ChainView[K, V, tuple[K, V]]:
        return _ChainView(self, "ItemsView", lambda together: list(together.items()))

    def __ior__(self, other: dict[K, V]) -> Self:
        self.maps[0].update(other)
        return self

    def __or__(self, other: ChainMap[K, V]) -> ChainMap[K, V]:
        return self | other._together()

    def __or__(self, other: dict[K, V]) -> ChainMap[K, V]:
        found = self.copy()
        found.maps[0].update(other)
        return found

    def __ror__(self, other: dict[K, V]) -> ChainMap[K, V]:
        result = dict(other)
        for mapping in reversed(self.maps):
            result.update(mapping)
        return ChainMap(result)

# What a `ChainMap` has at the time somebody looks.
class _ChainView[K, V, T]:
    def __init__(self, _mapping: ChainMap[K, V], _name: str, _look: Callable[[dict[K, V]], list[T]]) -> None:
        self._mapping = _mapping
        self._name = _name
        self._look = _look

    def __repr__(self) -> str:
        return f"{self._name}({self._mapping!r})"

    def __len__(self) -> int:
        return len(self._mapping)

    def __iter__(self) -> Iterator[T]:
        return iter(self._look(self._mapping._together()))

    def __contains__(self, item: T) -> bool:
        return item in self._look(self._mapping._together())
