# Later: BsdDbShelf
# A dictionary whose values are pickles in a database.
import dbm
from dbm.dumb import _DumbDatabase
from builtins.bytes import _bytes_decode, _str_encode
from pickle import DEFAULT_PROTOCOL, dumps, loads
from typing import Any, Callable, Iterator, Literal, Self, StrPath

def RefuseLater(allowed: bool, text: str) -> None: ...

class ShelveError(Exception): pass

class Shelf[V = Any]:
    def __init__(
        self, dict: dict[bytes, bytes] | _DumbDatabase, protocol: int | None = None, writeback: bool = False,
        keyencoding: str = "utf-8", *, serializer: Callable[[V, int], bytes] | None = None,
        deserializer: Callable[[bytes], V] | None = None,
    ) -> None:
        if (serializer is None) != (deserializer is None):
            raise ShelveError("serializer and deserializer must be defined together")
        self.dict = dict
        self.writeback = writeback
        self.keyencoding = keyencoding
        self.cache: dict[str, V] = {}
        self._protocol = DEFAULT_PROTOCOL if protocol is None else protocol
        self._serializer = serializer
        self._deserializer = deserializer
        self._is_open = True

    def _name(self, key: str) -> bytes:
        return _str_encode(key, self.keyencoding)

    def _names(self) -> list[bytes]:
        return list(self.dict) if isinstance(self.dict, dict) else self.dict.keys()

    def _needs_open(self) -> None:
        if not self._is_open:
            raise ValueError("invalid operation on closed shelf")

    def __iter__(self) -> Iterator[str]:
        return iter(self.keys())

    def keys(self) -> list[str]:
        self._needs_open()
        return [_bytes_decode(key, self.keyencoding) for key in self._names()]

    def values(self) -> list[V]:
        return [self[key] for key in self.keys()]

    def items(self) -> list[tuple[str, V]]:
        return [(key, self[key]) for key in self.keys()]

    def __len__(self) -> int:
        self._needs_open()
        return len(self.dict)

    def __contains__(self, key: str) -> bool:
        self._needs_open()
        return self._name(key) in self.dict

    def get(self, key: str) -> V | None:
        return self[key] if key in self else None

    def get(self, key: str, default: V) -> V:
        return self[key] if key in self else default

    def get(self, key: str, default: V | None) -> V | None:
        return self[key] if key in self else default

    def __getitem__(self, key: str) -> V:
        if key in self.cache:
            return self.cache[key]
        self._needs_open()
        data = self.dict[self._name(key)]
        if self._deserializer is None:
            value: V = loads(data)
        else:
            value = self._deserializer(data)
        if self.writeback:
            self.cache[key] = value
        return value

    def __setitem__(self, key: str, value: V) -> None:
        if self.writeback:
            self.cache[key] = value
        data = dumps(value, self._protocol) if self._serializer is None else self._serializer(value, self._protocol)
        self._needs_open()
        self.dict[self._name(key)] = data

    def __delitem__(self, key: str) -> None:
        self._needs_open()
        del self.dict[self._name(key)]
        self.cache.pop(key, None)

    def setdefault(self, key: str, default: V) -> V:
        if key not in self:
            self[key] = default
            return default
        return self[key]

    def pop(self, key: str) -> V:
        value = self[key]
        del self[key]
        return value

    def pop(self, key: str, default: V) -> V:
        return self.pop(key) if key in self else default

    def popitem(self) -> tuple[str, V]:
        for key in self.keys():
            return key, self.pop(key)
        raise KeyError()

    def clear(self) -> None:
        for key in self.keys():
            del self[key]

    def update(self, other: dict[str, V], /) -> None:
        for key, value in other.items():
            self[key] = value

    def sync(self) -> None:
        if self.writeback and self.cache:
            self.writeback = False
            for key, value in self.cache.items():
                self[key] = value
            self.writeback = True
            self.cache = {}
        if isinstance(self.dict, _DumbDatabase):
            self.dict.sync()

    def reorganize(self) -> None:
        self.sync()
        if isinstance(self.dict, _DumbDatabase):
            self.dict.reorganize()

    def close(self) -> None:
        if not self._is_open:
            return
        try:
            self.sync()
            if isinstance(self.dict, _DumbDatabase):
                self.dict.close()
        finally:
            self._is_open = False

    def __del__(self) -> None:
        self.close()

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *args: object) -> None:
        self.close()

class DbfilenameShelf[V = Any](Shelf[V]):
    def __init__(
        self, filename: StrPath, flag: str = "c", protocol: int | None = None, writeback: bool = False, *,
        serializer: Callable[[V, int], bytes] | None = None, deserializer: Callable[[bytes], V] | None = None,
    ) -> None:
        super().__init__(dbm.open(filename, flag), protocol, writeback, serializer=serializer,
                         deserializer=deserializer)

    def clear(self) -> None:
        self.cache.clear()
        self.dict.clear()

def open[V = Any](
    filename: StrPath, flag: Literal["c", "n"] = "c", protocol: int | None = None, writeback: bool = False, *,
    serializer: Callable[[V, int], bytes] | None = None, deserializer: Callable[[bytes], V] | None = None,
) -> DbfilenameShelf[V]:
    RefuseLater(False, "making a new shelf is not supported yet; "
                "use `shelve.Shelf(dbm.dumb.open(...))`, or the flag \"w\" for a shelf that is there")
    return DbfilenameShelf(filename, flag, protocol, writeback, serializer=serializer, deserializer=deserializer)

def open[V = Any](
    filename: StrPath, flag: str, protocol: int | None = None, writeback: bool = False, *,
    serializer: Callable[[V, int], bytes] | None = None, deserializer: Callable[[bytes], V] | None = None,
) -> DbfilenameShelf[V]:
    return DbfilenameShelf(filename, flag, protocol, writeback, serializer=serializer, deserializer=deserializer)
