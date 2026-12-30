# Later: ref.__callback__ finalize.peek KeyedRef WeakValueDictionary.data WeakKeyDictionary.data WeakSet.data
# Weak references: ways to an object that don't keep it.
import atexit
import sys
from traceback import format_exception
from typing import Callable, Iterable, Iterator, Self
def WeakObject[T](address: int) -> T: ...
def WeakStage() -> int: ...
def Same[A, B](value: A) -> B: ...

# Whether an object is still there, for some of the references to it.
class _Life:
    def __init__(self) -> None:
        self.is_over = False

# What is known about an object with weak references.
class _Watched:
    def __init__(self) -> None:
        # The address of the reference without a callback, which all who want one share.
        self.plain = 0
        self.life = _Life()
        # What takes hold of each reference with a callback, by the address of the reference.
        self.others: dict[int, Callable[[], Callable[[], object]]] = {}
        self.life_of_others = _Life()

# By the addresses of the objects. The runtime calls `_ended` when one of them goes away.
_watched: dict[int, _Watched] = {}
_told: list[Callable[[], object]] = []

def _ended(address: int) -> None:
    # 0 is for an object without an owner. In a cycle, first all references with a callback end (1),
    # the last ones with 2, and much later the others (3).
    stage = WeakStage()
    watched = _watched.get(address)
    if watched is not None:
        if stage != 3:
            _told.extend([hold() for hold in reversed(list(watched.others.values()))])
        watched.life_of_others.is_over = True
        watched.life_of_others = _Life()
        watched.others.clear()
        if stage == 0 or stage == 3:
            watched.life.is_over = True
            _watched.pop(address)
    if stage == 1 or not _told:
        return
    calls = _told[:]
    _told.clear()
    for call in calls:
        try:
            call()
        except BaseException as error:
            text = "".join(format_exception(error, chain=False))
            print(f"Exception ignored while calling weakref callback:\n{text}", end="", file=sys.stderr)

class ReferenceType[Weak]:
    __module__ = "weakref"

    def __init__(self, _object: Weak, callback: Callable[[ReferenceType[Weak]], object] | None) -> None:
        self._address = id(_object)
        watched = _watched.get(self._address)
        if watched is None:
            watched = _Watched()
            _watched[self._address] = watched
        self._watched = watched
        self._life = watched.life if callback is None else watched.life_of_others
        self._hash: int | None = None
        own = id(self)
        if callback is None:
            watched.plain = own
        else:
            watched.others[own] = lambda: _holding(WeakObject(own), callback)

    def __call__(self) -> Weak | None:
        if self._life.is_over:
            return None
        found: Weak = WeakObject(self._address)
        return found

    def __hash__(self) -> int:
        if self._hash is None:
            found = self()
            if found is None:
                raise TypeError("weak object has gone away")
            self._hash = hash(found)
        return self._hash

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, ReferenceType):
            return False
        first, second = self._object(), other._object()
        return self is other if first is None or second is None else first == second

    def _object(self) -> object:
        return self()

    def __repr__(self) -> str:
        found = self()
        if found is None:
            return f"<weakref at {id(self):#x}; dead>"
        return f"<weakref at {id(self):#x}; to '{type(found).__module__}.{type(found).__qualname__}' at {id(found):#x}>"

    # Its object doesn't have to tell this one any more.
    def _give_up(self) -> None:
        watched = self._watched
        if watched.plain == id(self):
            watched.plain = 0
        elif not self._life.is_over:
            watched.others.pop(id(self), None)
        if not watched.plain and not watched.others and not watched.life.is_over:
            _watched.pop(self._address, None)

def ReferenceType[Weak](
    object: Weak, callback: Callable[[ReferenceType[Weak]], object] | None = None, /
) -> ReferenceType[Weak]:
    watched = _watched.get(id(object))
    if callback is None and watched is not None and watched.plain:
        return WeakObject(watched.plain)
    return ReferenceType(_object=object, callback=callback)

ref = ReferenceType

def _holding[Weak](
    own: ReferenceType[Weak], callback: Callable[[ReferenceType[Weak]], object]
) -> Callable[[], object]:
    return lambda: callback(own)

def getweakrefcount[Weak](object: Weak, /) -> int:
    watched = _watched.get(id(object))
    return 0 if watched is None else len(watched.others) + (watched.plain != 0)

def getweakrefs[Weak](object: Weak, /) -> list[ReferenceType[Weak]]:
    found: list[ReferenceType[Weak]] = []
    watched = _watched.get(id(object))
    if watched is not None:
        if watched.plain:
            found.append(WeakObject(watched.plain))
        for own in reversed(list(watched.others)):
            found.append(WeakObject(own))
    return found

# An object that stands for another one. The compiler lets `_behind` find that for each attribute.
class ProxyType[Weak]:
    __module__ = "weakref"

    def __init__(self, _object: Weak, callback: Callable[[ProxyType[Weak]], object] | None) -> None:
        if callback is None:
            self._reference = ReferenceType(_object)
        else:
            own = id(self)
            self._reference = ReferenceType(_object, lambda gone: callback(WeakObject(own)))

    def __str__(self) -> str:
        return str(_behind(self))

    def __bool__(self) -> bool:
        return bool(_behind(self))

    def __eq__(self, other: ProxyType[Weak]) -> bool:
        return _behind(self) == _behind(other)

    def __eq__(self, other: Weak) -> bool:
        return _behind(self) == other

def _behind[Weak](proxy: ProxyType[Weak], /) -> Weak:
    found = proxy._reference()
    if found is None:
        raise ReferenceError("weakly-referenced object no longer exists")
    return found

class CallableProxyType:
    __module__ = "weakref"

# Nothing makes one of the other kind, so asking for both is the same.
ProxyTypes = ProxyType

def proxy[Weak](
    object: Weak, callback: Callable[[ProxyType[Weak]], object] | None = None, /
) -> ProxyType[Weak]:
    return ProxyType(object, callback)

# These functions wait for the end of a value, and only know the entries. So nothing keeps the
# dictionary or the set itself, which clears its entries when it goes away.
def _of_entry[K, Weak](data: dict[K, ReferenceType[Weak]], key: K, value: Weak) -> ReferenceType[Weak]:
    def forget(gone: ReferenceType[Weak]) -> None:
        if data.get(key) is gone:
            del data[key]
    return ReferenceType(value, forget)

def _of_key[Weak, V](data: dict[ReferenceType[Weak], V], key: Weak) -> ReferenceType[Weak]:
    def forget(gone: ReferenceType[Weak]) -> None:
        data.pop(gone, None)
    return ReferenceType(key, forget)

def _of_item[Weak](data: set[ReferenceType[Weak]], item: Weak) -> ReferenceType[Weak]:
    return ReferenceType(item, lambda gone: data.discard(gone))

class WeakValueDictionary[K, Weak]:
    __module__ = "weakref"

    def __init__(self) -> None:
        self._data: dict[K, ReferenceType[Weak]] = {}

    def _give_up(self) -> None:
        self._data.clear()

    def __getitem__(self, key: K) -> Weak:
        value = self._data[key]()
        if value is None:
            raise KeyError(key)
        return value

    def __setitem__(self, key: K, value: Weak) -> None:
        self._data[key] = _of_entry(self._data, key, value)

    def __delitem__(self, key: K) -> None:
        del self._data[key]

    def __len__(self) -> int:
        return len(self._data)

    def __contains__(self, key: K) -> bool:
        found = self._data.get(key)
        return found is not None and found() is not None

    def __iter__(self) -> Iterator[K]:
        for key, found in self._data.copy().items():
            if found() is not None:
                yield key

    def __repr__(self) -> str:
        return f"<WeakValueDictionary at {id(self):#x}>"

    def __eq__(self, other: WeakValueDictionary[K, Weak]) -> bool:
        return dict(self.items()) == dict(other.items())

    def __eq__(self, other: dict[K, Weak]) -> bool:
        return dict(self.items()) == other

    def __or__(self, other: WeakValueDictionary[K, Weak]) -> WeakValueDictionary[K, Weak]:
        made = self.copy()
        made.update(other)
        return made

    def __or__(self, other: dict[K, Weak]) -> WeakValueDictionary[K, Weak]:
        made = self.copy()
        made.update(other)
        return made

    def __ror__(self, other: dict[K, Weak]) -> WeakValueDictionary[K, Weak]:
        made: WeakValueDictionary[K, Weak] = WeakValueDictionary()
        made.update(other)
        made.update(self)
        return made

    def __ior__(self, other: WeakValueDictionary[K, Weak]) -> Self:
        self.update(other)
        return self

    def __ior__(self, other: dict[K, Weak]) -> Self:
        self.update(other)
        return self

    def __ior__(self, other: Iterable[tuple[K, Weak]]) -> Self:
        self.update(other)
        return self

    def copy(self) -> WeakValueDictionary[K, Weak]:
        made: WeakValueDictionary[K, Weak] = WeakValueDictionary()
        for key, value in self.items():
            made[key] = value
        return made

    def get(self, key: K, /) -> Weak | None:
        found = self._data.get(key)
        return None if found is None else found()

    def get[D](self, key: K, default: D) -> Weak | D:
        found = self._data.get(key)
        value = None if found is None else found()
        return default if value is None else value

    def keys(self) -> Iterator[K]:
        yield from self

    def values(self) -> Iterator[Weak]:
        for found in self._data.copy().values():
            value = found()
            if value is not None:
                yield value

    def items(self) -> Iterator[tuple[K, Weak]]:
        for key, found in self._data.copy().items():
            value = found()
            if value is not None:
                yield key, value

    def itervaluerefs(self) -> Iterator[ReferenceType[Weak]]:
        yield from self._data.copy().values()

    def valuerefs(self) -> list[ReferenceType[Weak]]:
        return list(self._data.values())

    def pop(self, key: K) -> Weak:
        value = self._data.pop(key)()
        if value is None:
            raise KeyError(key)
        return value

    def pop[D](self, key: K, default: D) -> Weak | D:
        found = self._data.pop(key, None)
        value = None if found is None else found()
        return default if value is None else value

    def popitem(self) -> tuple[K, Weak]:
        while True:
            key, found = self._data.popitem()
            value = found()
            if value is not None:
                return key, value

    def setdefault(self, key: K, default: Weak) -> Weak:
        value = self.get(key)
        if value is None:
            self[key] = default
            return default
        return value

    def clear(self) -> None:
        self._data.clear()

    def update(self, other: WeakValueDictionary[K, Weak], /) -> None:
        for key, value in other.items():
            self[key] = value

    def update(self, other: dict[K, Weak], /) -> None:
        for key, value in other.items():
            self[key] = value

    def update(self, other: Iterable[tuple[K, Weak]], /) -> None:
        for key, value in other:
            self[key] = value

    def update(self, /, **kwargs: Weak) -> None:
        more: dict[K, Weak] = Same(kwargs)
        self.update(more)

    def update(self, other: WeakValueDictionary[K, Weak], /, **kwargs: Weak) -> None:
        self.update(other)
        self.update(**kwargs)

    def update(self, other: dict[K, Weak], /, **kwargs: Weak) -> None:
        self.update(other)
        self.update(**kwargs)

    def update(self, other: Iterable[tuple[K, Weak]], /, **kwargs: Weak) -> None:
        self.update(other)
        self.update(**kwargs)

def WeakValueDictionary[K, Weak](other: WeakValueDictionary[K, Weak], /) -> WeakValueDictionary[K, Weak]:
    new: WeakValueDictionary[K, Weak] = WeakValueDictionary()
    new.update(other)
    return new

def WeakValueDictionary[K, Weak](other: dict[K, Weak], /) -> WeakValueDictionary[K, Weak]:
    new: WeakValueDictionary[K, Weak] = WeakValueDictionary()
    new.update(other)
    return new

def WeakValueDictionary[K, Weak](other: Iterable[tuple[K, Weak]], /) -> WeakValueDictionary[K, Weak]:
    new: WeakValueDictionary[K, Weak] = WeakValueDictionary()
    new.update(other)
    return new

def WeakValueDictionary[K, Weak](other: WeakValueDictionary[K, Weak], /, **kw: Weak) -> WeakValueDictionary[K, Weak]:
    new: WeakValueDictionary[K, Weak] = WeakValueDictionary()
    new.update(other)
    new.update(**kw)
    return new

def WeakValueDictionary[K, Weak](other: dict[K, Weak], /, **kw: Weak) -> WeakValueDictionary[K, Weak]:
    new: WeakValueDictionary[K, Weak] = WeakValueDictionary()
    new.update(other)
    new.update(**kw)
    return new

def WeakValueDictionary[K, Weak](other: Iterable[tuple[K, Weak]], /, **kw: Weak) -> WeakValueDictionary[K, Weak]:
    new: WeakValueDictionary[K, Weak] = WeakValueDictionary()
    new.update(other)
    new.update(**kw)
    return new

def WeakValueDictionary[Weak](**kw: Weak) -> WeakValueDictionary[str, Weak]:
    new: WeakValueDictionary[str, Weak] = WeakValueDictionary()
    new.update(**kw)
    return new

class WeakKeyDictionary[Weak, V]:
    __module__ = "weakref"

    def __init__(self) -> None:
        self._data: dict[ReferenceType[Weak], V] = {}

    def _give_up(self) -> None:
        self._data.clear()

    def __getitem__(self, key: Weak) -> V:
        return self._data[ReferenceType(key)]

    def __setitem__(self, key: Weak, value: V) -> None:
        self._data[_of_key(self._data, key)] = value

    def __delitem__(self, key: Weak) -> None:
        del self._data[ReferenceType(key)]

    def __len__(self) -> int:
        return len(self._data)

    def __contains__(self, key: Weak) -> bool:
        return ReferenceType(key) in self._data

    def __iter__(self) -> Iterator[Weak]:
        for found in self._data.copy():
            key = found()
            if key is not None:
                yield key

    def __repr__(self) -> str:
        return f"<WeakKeyDictionary at {id(self):#x}>"

    def __eq__(self, other: WeakKeyDictionary[Weak, V]) -> bool:
        return dict(self.items()) == dict(other.items())

    def __eq__(self, other: dict[Weak, V]) -> bool:
        return dict(self.items()) == other

    def __or__(self, other: WeakKeyDictionary[Weak, V]) -> WeakKeyDictionary[Weak, V]:
        made = self.copy()
        made.update(other)
        return made

    def __or__(self, other: dict[Weak, V]) -> WeakKeyDictionary[Weak, V]:
        made = self.copy()
        made.update(other)
        return made

    def __ror__(self, other: dict[Weak, V]) -> WeakKeyDictionary[Weak, V]:
        made: WeakKeyDictionary[Weak, V] = WeakKeyDictionary()
        made.update(other)
        made.update(self)
        return made

    def __ior__(self, other: WeakKeyDictionary[Weak, V]) -> Self:
        self.update(other)
        return self

    def __ior__(self, other: dict[Weak, V]) -> Self:
        self.update(other)
        return self

    def __ior__(self, other: Iterable[tuple[Weak, V]]) -> Self:
        self.update(other)
        return self

    def copy(self) -> WeakKeyDictionary[Weak, V]:
        made: WeakKeyDictionary[Weak, V] = WeakKeyDictionary()
        for key, value in self.items():
            made[key] = value
        return made

    def get(self, key: Weak, /) -> V | None:
        return self._data.get(ReferenceType(key))

    def get[D](self, key: Weak, default: D) -> V | D:
        return self._data.get(ReferenceType(key), default)

    def keys(self) -> Iterator[Weak]:
        yield from self

    def values(self) -> Iterator[V]:
        for found, value in self._data.copy().items():
            if found() is not None:
                yield value

    def items(self) -> Iterator[tuple[Weak, V]]:
        for found, value in self._data.copy().items():
            key = found()
            if key is not None:
                yield key, value

    def keyrefs(self) -> list[ReferenceType[Weak]]:
        return list(self._data)

    def pop(self, key: Weak) -> V:
        return self._data.pop(ReferenceType(key))

    def pop[D](self, key: Weak, default: D) -> V | D:
        return self._data.pop(ReferenceType(key), default)

    def popitem(self) -> tuple[Weak, V]:
        while True:
            found, value = self._data.popitem()
            key = found()
            if key is not None:
                return key, value

    def setdefault(self, key: Weak, default: V) -> V:
        return self._data.setdefault(_of_key(self._data, key), default)

    def clear(self) -> None:
        self._data.clear()

    def update(self, dict: WeakKeyDictionary[Weak, V], /) -> None:
        for key, value in dict.items():
            self[key] = value

    def update(self, dict: dict[Weak, V], /) -> None:
        for key, value in dict.items():
            self[key] = value

    def update(self, dict: Iterable[tuple[Weak, V]], /) -> None:
        for key, value in dict:
            self[key] = value

def WeakKeyDictionary[Weak, V](dict: WeakKeyDictionary[Weak, V]) -> WeakKeyDictionary[Weak, V]:
    new: WeakKeyDictionary[Weak, V] = WeakKeyDictionary()
    new.update(dict)
    return new

def WeakKeyDictionary[Weak, V](dict: dict[Weak, V]) -> WeakKeyDictionary[Weak, V]:
    new: WeakKeyDictionary[Weak, V] = WeakKeyDictionary()
    new.update(dict)
    return new

def WeakKeyDictionary[Weak, V](dict: Iterable[tuple[Weak, V]]) -> WeakKeyDictionary[Weak, V]:
    new: WeakKeyDictionary[Weak, V] = WeakKeyDictionary()
    new.update(dict)
    return new

class WeakSet[Weak]:
    __module__ = "_weakrefset"

    def __init__(self, data: Iterable[Weak] | None = None) -> None:
        self._data: set[ReferenceType[Weak]] = set()
        if data is not None:
            self.update(data)

    def _give_up(self) -> None:
        self._data.clear()

    def _references(self, items: Iterable[Weak]) -> set[ReferenceType[Weak]]:
        return {ReferenceType(item) for item in items}

    def _made(self, found: Iterable[ReferenceType[Weak]]) -> WeakSet[Weak]:
        made: WeakSet[Weak] = WeakSet()
        for reference in found:
            item = reference()
            if item is not None:
                made.add(item)
        return made

    def __iter__(self) -> Iterator[Weak]:
        for found in self._data.copy():
            item = found()
            if item is not None:
                yield item

    def __len__(self) -> int:
        return len(self._data)

    def __contains__(self, item: Weak) -> bool:
        return ReferenceType(item) in self._data

    def __repr__(self) -> str:
        return repr(self._data)

    def add(self, item: Weak) -> None:
        self._data.add(_of_item(self._data, item))

    def clear(self) -> None:
        self._data.clear()

    def copy(self) -> WeakSet[Weak]:
        return WeakSet(self)

    def pop(self) -> Weak:
        while self._data:
            item = self._data.pop()()
            if item is not None:
                return item
        raise KeyError("pop from empty WeakSet")

    def remove(self, item: Weak) -> None:
        self._data.remove(ReferenceType(item))

    def discard(self, item: Weak) -> None:
        self._data.discard(ReferenceType(item))

    def update(self, other: Iterable[Weak]) -> None:
        for item in other:
            self.add(item)

    def __ior__(self, other: WeakSet[Weak]) -> Self:
        self.update(other)
        return self

    def __ior__(self, other: set[Weak]) -> Self:
        self.update(other)
        return self

    def __ior__(self, other: list[Weak]) -> Self:
        self.update(other)
        return self

    def difference(self, other: Iterable[Weak]) -> WeakSet[Weak]:
        made = self.copy()
        made.difference_update(other)
        return made

    def __sub__(self, other: WeakSet[Weak]) -> WeakSet[Weak]:
        return self.difference(other)

    def __sub__(self, other: set[Weak]) -> WeakSet[Weak]:
        return self.difference(other)

    def __sub__(self, other: list[Weak]) -> WeakSet[Weak]:
        return self.difference(other)

    def difference_update(self, other: Iterable[Weak]) -> None:
        self._data.difference_update(self._references(other))

    def __isub__(self, other: WeakSet[Weak]) -> Self:
        self.difference_update(other)
        return self

    def __isub__(self, other: set[Weak]) -> Self:
        self.difference_update(other)
        return self

    def __isub__(self, other: list[Weak]) -> Self:
        self.difference_update(other)
        return self

    def intersection(self, other: Iterable[Weak]) -> WeakSet[Weak]:
        return WeakSet([item for item in other if item in self])

    def __and__(self, other: WeakSet[Weak]) -> WeakSet[Weak]:
        return self.intersection(other)

    def __and__(self, other: set[Weak]) -> WeakSet[Weak]:
        return self.intersection(other)

    def __and__(self, other: list[Weak]) -> WeakSet[Weak]:
        return self.intersection(other)

    def intersection_update(self, other: Iterable[Weak]) -> None:
        self._data.intersection_update(self._references(other))

    def __iand__(self, other: WeakSet[Weak]) -> Self:
        self.intersection_update(other)
        return self

    def __iand__(self, other: set[Weak]) -> Self:
        self.intersection_update(other)
        return self

    def __iand__(self, other: list[Weak]) -> Self:
        self.intersection_update(other)
        return self

    def issubset(self, other: Iterable[Weak]) -> bool:
        return self._data.issubset(self._references(other))

    def __le__(self, other: WeakSet[Weak]) -> bool:
        return self.issubset(other)

    def __le__(self, other: set[Weak]) -> bool:
        return self.issubset(other)

    def __le__(self, other: list[Weak]) -> bool:
        return self.issubset(other)

    def __lt__(self, other: WeakSet[Weak]) -> bool:
        return self._data < self._references(other)

    def __lt__(self, other: set[Weak]) -> bool:
        return self._data < self._references(other)

    def __lt__(self, other: list[Weak]) -> bool:
        return self._data < self._references(other)

    def issuperset(self, other: Iterable[Weak]) -> bool:
        return self._data.issuperset(self._references(other))

    def __ge__(self, other: WeakSet[Weak]) -> bool:
        return self.issuperset(other)

    def __ge__(self, other: set[Weak]) -> bool:
        return self.issuperset(other)

    def __ge__(self, other: list[Weak]) -> bool:
        return self.issuperset(other)

    def __gt__(self, other: WeakSet[Weak]) -> bool:
        return self._data > self._references(other)

    def __gt__(self, other: set[Weak]) -> bool:
        return self._data > self._references(other)

    def __gt__(self, other: list[Weak]) -> bool:
        return self._data > self._references(other)

    # New references would change what is known about the objects while they are compared.
    def __eq__(self, other: WeakSet[Weak]) -> bool:
        return set(self) == set(other)

    def symmetric_difference(self, other: Iterable[Weak]) -> WeakSet[Weak]:
        made = self.copy()
        made.symmetric_difference_update(other)
        return made

    def __xor__(self, other: WeakSet[Weak]) -> WeakSet[Weak]:
        return self.symmetric_difference(other)

    def __xor__(self, other: set[Weak]) -> WeakSet[Weak]:
        return self.symmetric_difference(other)

    def __xor__(self, other: list[Weak]) -> WeakSet[Weak]:
        return self.symmetric_difference(other)

    def symmetric_difference_update(self, other: Iterable[Weak]) -> None:
        for item in list(other):
            if item in self:
                self.discard(item)
            else:
                self.add(item)

    def __ixor__(self, other: WeakSet[Weak]) -> Self:
        self.symmetric_difference_update(other)
        return self

    def __ixor__(self, other: set[Weak]) -> Self:
        self.symmetric_difference_update(other)
        return self

    def __ixor__(self, other: list[Weak]) -> Self:
        self.symmetric_difference_update(other)
        return self

    def union(self, other: Iterable[Weak]) -> WeakSet[Weak]:
        made = self.copy()
        made.update(other)
        return made

    def __or__(self, other: WeakSet[Weak]) -> WeakSet[Weak]:
        return self.union(other)

    def __or__(self, other: set[Weak]) -> WeakSet[Weak]:
        return self.union(other)

    def __or__(self, other: list[Weak]) -> WeakSet[Weak]:
        return self.union(other)

    def isdisjoint(self, other: Iterable[Weak]) -> bool:
        return not self.intersection(other)

# A function that waits for the end of an object, or for the end of the program.
class _Waiting:
    def __init__(self) -> None:
        self.is_there = True
        self.at_exit = True
        self.run: Callable[[], object] = lambda: None

_waiting: dict[int, _Waiting] = {}
_numbers = [0]

def _run_at_exit() -> None:
    while True:
        last = max([number for number, entry in _waiting.items() if entry.at_exit], default=None)
        if last is None:
            break
        try:
            _waiting[last].run()
        except Exception as error:
            print("".join(format_exception(error)), end="", file=sys.stderr)
    # Nothing waits any more for what goes away from now on.
    _numbers[0] = -1

# What `detach` returns. The program can only find out that there was something.
class _Parts:
    pass

class finalize[Weak, R]:
    __module__ = "weakref"

    def __init__(self, _object: Weak, call: Callable[[], R]) -> None:
        if _numbers[0] == 0 and not _waiting:
            atexit.register(_run_at_exit)
        _numbers[0] += 1
        self._number = _numbers[0]
        self._call = call
        self._state = _Waiting()
        self._state.run = lambda: self()
        _waiting[self._number] = self._state
        state = self._state
        self._reference: ReferenceType[Weak] | None = ReferenceType(_object, lambda gone: state.run())

    # Whether this is the call or the end that counts.
    def _take(self) -> bool:
        if not self._state.is_there:
            return False
        self._state.is_there = False
        self._state.at_exit = False
        self._state.run = lambda: None
        self._reference = None
        _waiting.pop(self._number, None)
        return _numbers[0] >= 0

    def __call__(self, _: object = None) -> R | None:
        if self._take():
            return self._call()
        return None

    def detach(self) -> _Parts | None:
        return _Parts() if self._take() else None

    @property
    def alive(self) -> bool:
        return self._state.is_there

    @property
    def atexit(self) -> bool:
        return self._state.at_exit

    @atexit.setter
    def atexit(self, value: bool) -> None:
        if self._state.is_there:
            self._state.at_exit = value

    def __repr__(self) -> str:
        found = None if self._reference is None else self._reference()
        if found is None:
            return f"<finalize object at {id(self):#x}; dead>"
        return f"<finalize object at {id(self):#x}; for '{type(found).__name__}' at {id(found):#x}>"

def finalize[Weak, **P, R](
    obj: Weak, func: Callable[P, R], /, *args: P.args, **kwargs: P.kwargs
) -> finalize[Weak, R]:
    return finalize(_object=obj, call=lambda: func(*args, **kwargs))

# `read` finds the method of an object again.
class WeakMethod[Weak, F]:
    __module__ = "weakref"

    def __init__(
        self,
        meth: Weak,
        callback: Callable[[WeakMethod[Weak, F]], object] | None = None,
        *,
        read: Callable[[Weak], F],
        name: str,
    ) -> None:
        self._read = read
        self._name = name
        if callback is None:
            self._reference = ReferenceType(meth)
        else:
            own = id(self)
            self._reference = ReferenceType(meth, lambda gone: callback(WeakObject(own)))

    def __call__(self) -> F | None:
        found = self._reference()
        return None if found is None else self._read(found)

    def __hash__(self) -> int:
        return hash(self._reference)

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, WeakMethod):
            return False
        first, second = self._object(), other._object()
        if first is None or second is None:
            return self is other
        return self._name == other._name and first == second

    def _object(self) -> object:
        return self._reference()

    def __repr__(self) -> str:
        return repr(self._reference)
