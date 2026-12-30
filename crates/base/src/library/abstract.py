# The abstract collections of `collections.abc`, for classes of a program that are based on them.
# As a type, such a name mostly stands for something built in.
from abc import abstractmethod
from typing import Iterable, Iterator, Self

def Same[A, B](value: A) -> B: ...

class _Hashable:
    @abstractmethod
    def __hash__(self) -> int: ...

class _Iterable[T]:
    @abstractmethod
    def __iter__(self) -> Iterator[T]: ...

# Python has `Iterable` as its base.
class _Iterator[T]:
    def __iter__(self) -> Self:
        return self

    @abstractmethod
    def __next__(self) -> T: ...

class _Collection[T](_Iterable[T]):
    @abstractmethod
    def __len__(self) -> int: ...

    @abstractmethod
    def __contains__(self, item: T) -> bool: ...

class _Sequence[T](_Iterable[T]):
    @abstractmethod
    def __getitem__(self, index: int) -> T: ...

    @abstractmethod
    def __len__(self) -> int: ...

    def __iter__(self) -> Iterator[T]:
        i = 0
        while True:
            try:
                item = self[i]
            except IndexError:
                return
            yield item
            i += 1

    def __contains__(self, value: T) -> bool:
        for item in self:
            if value in (item,):
                return True
        return False

    def __reversed__(self) -> Iterator[T]:
        for i in reversed(range(len(self))):
            yield self[i]

    def index(self, value: T, start: int = 0, stop: int | None = None) -> int:
        i = max(len(self) + start, 0) if start < 0 else start
        end = stop
        if end is not None and end < 0:
            end += len(self)
        while end is None or i < end:
            try:
                item = self[i]
            except IndexError:
                break
            if value in (item,):
                return i
            i += 1
        raise ValueError

    def count(self, value: T) -> int:
        return sum(1 for item in self if value in (item,))

class _MutableSequence[T](_Sequence[T]):
    @abstractmethod
    def __setitem__(self, index: int, value: T) -> None: ...

    @abstractmethod
    def __delitem__(self, index: int) -> None: ...

    @abstractmethod
    def insert(self, index: int, value: T) -> None: ...

    def append(self, value: T) -> None:
        self.insert(len(self), value)

    def clear(self) -> None:
        try:
            while True:
                self.pop()
        except IndexError:
            pass

    def reverse(self) -> None:
        n = len(self)
        for i in range(n // 2):
            self[i], self[n - i - 1] = self[n - i - 1], self[i]

    def extend(self, values: Iterable[T]) -> None:
        for value in values:
            self.append(value)

    def pop(self, index: int = -1) -> T:
        value = self[index]
        del self[index]
        return value

    def remove(self, value: T) -> None:
        del self[self.index(value)]

    def __iadd__(self, values: Iterable[T]) -> Self:
        self.extend(values)
        return self

class _Mapping[K, V](_Iterable[K]):
    @abstractmethod
    def __getitem__(self, key: K) -> V: ...

    @abstractmethod
    def __len__(self) -> int: ...

    def get(self, key: K, default: V) -> V:
        try:
            return self[key]
        except KeyError:
            return default

    def get(self, key: K, default: V | None = None) -> V | None:
        try:
            return self[key]
        except KeyError:
            return default

    def __contains__(self, key: K) -> bool:
        try:
            self[key]
        except KeyError:
            return False
        return True

    def keys(self) -> _KeysView[K, V]:
        return _KeysView(self)

    def items(self) -> _ItemsView[K, V]:
        return _ItemsView(self)

    def values(self) -> _ValuesView[K, V]:
        return _ValuesView(self)

    def __eq__(self, other: _Mapping[K, V]) -> bool:
        return dict(self.items()) == dict(other.items())

    def __eq__(self, other: dict[K, V]) -> bool:
        return dict(self.items()) == other

class _MutableMapping[K, V](_Mapping[K, V]):
    @abstractmethod
    def __setitem__(self, key: K, value: V) -> None: ...

    @abstractmethod
    def __delitem__(self, key: K) -> None: ...

    def pop(self, key: K) -> V:
        value = self[key]
        del self[key]
        return value

    def pop(self, key: K, default: V) -> V:
        try:
            value = self[key]
        except KeyError:
            return default
        del self[key]
        return value

    def pop(self, key: K, default: V | None) -> V | None:
        try:
            value = self[key]
        except KeyError:
            return default
        del self[key]
        return value

    def popitem(self) -> tuple[K, V]:
        for key in self:
            break
        else:
            raise KeyError
        value = self[key]
        del self[key]
        return key, value

    def clear(self) -> None:
        try:
            while True:
                self.popitem()
        except KeyError:
            pass

    def update(self, other: _Mapping[K, V], /) -> None:
        for key in other:
            self[key] = other[key]

    def update(self, other: dict[K, V], /) -> None:
        for key, value in other.items():
            self[key] = value

    def update(self, other: Iterable[tuple[K, V]], /) -> None:
        for key, value in other:
            self[key] = value

    def update(self, /, **others: V) -> None:
        more: dict[K, V] = Same(others)
        for key, value in more.items():
            self[key] = value

    def setdefault(self, key: K, default: V) -> V:
        try:
            return self[key]
        except KeyError:
            self[key] = default
        return default

class _Set[T](_Iterable[T]):
    @abstractmethod
    def __contains__(self, item: T) -> bool: ...

    @abstractmethod
    def __len__(self) -> int: ...

    def _is_inside[X](self, other: X) -> bool:
        if len(self) > len(other):
            return False
        for item in self:
            if item not in other:
                return False
        return True

    def _is_around[X](self, other: X) -> bool:
        if len(self) < len(other):
            return False
        for item in other:
            if item not in self:
                return False
        return True

    def __le__(self, other: _Set[T]) -> bool:
        return self._is_inside(other)

    def __le__(self, other: set[T]) -> bool:
        return self._is_inside(other)

    def __lt__(self, other: _Set[T]) -> bool:
        return len(self) < len(other) and self._is_inside(other)

    def __lt__(self, other: set[T]) -> bool:
        return len(self) < len(other) and self._is_inside(other)

    def __ge__(self, other: _Set[T]) -> bool:
        return self._is_around(other)

    def __ge__(self, other: set[T]) -> bool:
        return self._is_around(other)

    def __gt__(self, other: _Set[T]) -> bool:
        return len(self) > len(other) and self._is_around(other)

    def __gt__(self, other: set[T]) -> bool:
        return len(self) > len(other) and self._is_around(other)

    def __eq__(self, other: _Set[T]) -> bool:
        return len(self) == len(other) and self._is_inside(other)

    def __eq__(self, other: set[T]) -> bool:
        return len(self) == len(other) and self._is_inside(other)

    @classmethod
    def _from_iterable(cls, items: list[T]) -> Self:
        return cls(items)

    def __and__(self, other: _Set[T]) -> Self:
        return self._from_iterable([item for item in other if item in self])

    def __and__(self, other: set[T]) -> Self:
        return self._from_iterable([item for item in other if item in self])

    def __and__(self, other: list[T]) -> Self:
        return self._from_iterable([item for item in other if item in self])

    def __rand__(self, other: set[T]) -> Self:
        return self._from_iterable([item for item in other if item in self])

    def __rand__(self, other: list[T]) -> Self:
        return self._from_iterable([item for item in other if item in self])

    def isdisjoint(self, other: Iterable[T]) -> bool:
        for item in other:
            if item in self:
                return False
        return True

    def __or__(self, other: _Set[T]) -> Self:
        return self._from_iterable([*self, *other])

    def __or__(self, other: set[T]) -> Self:
        return self._from_iterable([*self, *other])

    def __or__(self, other: list[T]) -> Self:
        return self._from_iterable([*self, *other])

    def __ror__(self, other: set[T]) -> Self:
        return self._from_iterable([*self, *other])

    def __ror__(self, other: list[T]) -> Self:
        return self._from_iterable([*self, *other])

    def __sub__(self, other: _Set[T]) -> Self:
        return self._from_iterable([item for item in self if item not in other])

    def __sub__(self, other: set[T]) -> Self:
        return self._from_iterable([item for item in self if item not in other])

    def __sub__(self, other: list[T]) -> Self:
        return self._from_iterable([item for item in self if item not in other])

    def __rsub__(self, other: set[T]) -> Self:
        return self._from_iterable([item for item in other if item not in self])

    def __rsub__(self, other: list[T]) -> Self:
        return self._from_iterable([item for item in other if item not in self])

    def __xor__(self, other: _Set[T]) -> Self:
        all = self._from_iterable([*other])
        return (self - all) | (all - self)

    def __xor__(self, other: set[T]) -> Self:
        all = self._from_iterable([*other])
        return (self - all) | (all - self)

    def __xor__(self, other: list[T]) -> Self:
        all = self._from_iterable([*other])
        return (self - all) | (all - self)

    def __rxor__(self, other: set[T]) -> Self:
        all = self._from_iterable([*other])
        return (self - all) | (all - self)

    def __rxor__(self, other: list[T]) -> Self:
        all = self._from_iterable([*other])
        return (self - all) | (all - self)

class _MutableSet[T](_Set[T]):
    @abstractmethod
    def add(self, value: T) -> None: ...

    @abstractmethod
    def discard(self, value: T) -> None: ...

    def remove(self, value: T) -> None:
        if value not in self:
            raise KeyError(value)
        self.discard(value)

    def pop(self) -> T:
        for value in self:
            break
        else:
            raise KeyError
        self.discard(value)
        return value

    def clear(self) -> None:
        try:
            while True:
                self.pop()
        except KeyError:
            pass

    def __ior__(self, other: _Set[T]) -> Self:
        for value in other:
            self.add(value)
        return self

    def __ior__(self, other: set[T]) -> Self:
        for value in other:
            self.add(value)
        return self

    def __ior__(self, other: list[T]) -> Self:
        for value in other:
            self.add(value)
        return self

    def __iand__(self, other: _Set[T]) -> Self:
        for value in self - self._from_iterable([*other]):
            self.discard(value)
        return self

    def __iand__(self, other: set[T]) -> Self:
        for value in self - self._from_iterable([*other]):
            self.discard(value)
        return self

    def __iand__(self, other: list[T]) -> Self:
        for value in self - self._from_iterable([*other]):
            self.discard(value)
        return self

    def __ixor__(self, other: _Set[T]) -> Self:
        for value in self._from_iterable([*other]):
            if value in self:
                self.discard(value)
            else:
                self.add(value)
        return self

    def __ixor__(self, other: set[T]) -> Self:
        for value in self._from_iterable([*other]):
            if value in self:
                self.discard(value)
            else:
                self.add(value)
        return self

    def __ixor__(self, other: list[T]) -> Self:
        for value in self._from_iterable([*other]):
            if value in self:
                self.discard(value)
            else:
                self.add(value)
        return self

    def __isub__(self, other: _Set[T]) -> Self:
        for value in other:
            self.discard(value)
        return self

    def __isub__(self, other: set[T]) -> Self:
        for value in other:
            self.discard(value)
        return self

    def __isub__(self, other: list[T]) -> Self:
        for value in other:
            self.discard(value)
        return self

# What `keys()`, `items()` and `values()` of a mapping give.

class _SetView[T](_Iterable[T]):
    @abstractmethod
    def __contains__(self, item: T) -> bool: ...

    def isdisjoint(self, other: Iterable[T]) -> bool:
        return set(self).isdisjoint(other)

    def __eq__(self, other: set[T]) -> bool:
        return set(self) == other

    def __eq__(self, other: _SetView[T]) -> bool:
        return set(self) == set(other)

    def __le__(self, other: set[T]) -> bool:
        return set(self) <= other

    def __le__(self, other: _SetView[T]) -> bool:
        return set(self) <= set(other)

    def __lt__(self, other: set[T]) -> bool:
        return set(self) < other

    def __lt__(self, other: _SetView[T]) -> bool:
        return set(self) < set(other)

    def __ge__(self, other: set[T]) -> bool:
        return set(self) >= other

    def __ge__(self, other: _SetView[T]) -> bool:
        return set(self) >= set(other)

    def __gt__(self, other: set[T]) -> bool:
        return set(self) > other

    def __gt__(self, other: _SetView[T]) -> bool:
        return set(self) > set(other)

    def __and__(self, other: set[T]) -> set[T]:
        return set(self) & other

    def __and__(self, other: _SetView[T]) -> set[T]:
        return set(self) & set(other)

    def __rand__(self, other: set[T]) -> set[T]:
        return other & set(self)

    def __or__(self, other: set[T]) -> set[T]:
        return set(self) | other

    def __or__(self, other: _SetView[T]) -> set[T]:
        return set(self) | set(other)

    def __ror__(self, other: set[T]) -> set[T]:
        return other | set(self)

    def __sub__(self, other: set[T]) -> set[T]:
        return set(self) - other

    def __sub__(self, other: _SetView[T]) -> set[T]:
        return set(self) - set(other)

    def __rsub__(self, other: set[T]) -> set[T]:
        return other - set(self)

    def __xor__(self, other: set[T]) -> set[T]:
        return set(self) ^ other

    def __xor__(self, other: _SetView[T]) -> set[T]:
        return set(self) ^ set(other)

    def __rxor__(self, other: set[T]) -> set[T]:
        return other ^ set(self)

class _KeysView[K, V](_SetView[K]):
    def __init__(self, mapping: _Mapping[K, V]) -> None:
        self._mapping = mapping

    def __len__(self) -> int:
        return len(self._mapping)

    def __repr__(self) -> str:
        return f"KeysView({self._mapping!r})"

    def __contains__(self, key: K) -> bool:
        return key in self._mapping

    def __iter__(self) -> Iterator[K]:
        yield from self._mapping

class _ItemsView[K, V](_SetView[tuple[K, V]]):
    def __init__(self, mapping: _Mapping[K, V]) -> None:
        self._mapping = mapping

    def __len__(self) -> int:
        return len(self._mapping)

    def __repr__(self) -> str:
        return f"ItemsView({self._mapping!r})"

    def __contains__(self, item: tuple[K, V]) -> bool:
        key, value = item
        try:
            own = self._mapping[key]
        except KeyError:
            return False
        return value in (own,)

    def __iter__(self) -> Iterator[tuple[K, V]]:
        for key in self._mapping:
            yield key, self._mapping[key]

class _ValuesView[K, V](_Iterable[V]):
    def __init__(self, mapping: _Mapping[K, V]) -> None:
        self._mapping = mapping

    def __len__(self) -> int:
        return len(self._mapping)

    def __repr__(self) -> str:
        return f"ValuesView({self._mapping!r})"

    def __contains__(self, value: V) -> bool:
        return any(value in (self._mapping[key],) for key in self._mapping)

    def __iter__(self) -> Iterator[V]:
        for key in self._mapping:
            yield self._mapping[key]
