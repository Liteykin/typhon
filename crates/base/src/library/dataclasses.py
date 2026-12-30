from copy import deepcopy
from typing import Any, Callable, Never

def RefuseLater(allowed: bool, text: str) -> None: ...

MISSING = sentinel("MISSING")

class FrozenInstanceError(AttributeError): pass

# What `setattr` and `delattr` do with an object of a frozen class.
def _frozen(action: str, name: str) -> Never:
    raise FrozenInstanceError(f"cannot {action} field {name!r}")

# The compiler makes one for each line of a data class. The type is only there if it is a text.
class Field[T = Any]:
    def __init__(
        self, name: str, type: str | None, default: Any, default_factory: Callable[[], Any] | MISSING, init: bool,
        repr: bool, hash: bool | None, compare: bool, metadata: dict[str, Any] | None, doc: str | None, kw_only: bool,
        kind: str,
    ) -> None:
        self.name = name
        self._type = type
        self.default = default
        self.default_factory = default_factory
        self.init = init
        self.repr = repr
        self.hash = hash
        self.compare = compare
        self.metadata: frozendict[str, Any] = frozendict({} if metadata is None else metadata)
        self.doc = doc
        self.kw_only = kw_only
        self._kind = kind

    @property
    def type(self) -> str:
        RefuseLater(self._type is not None, "the `type` of a field without `from __future__ import annotations` is not supported yet")
        return self._type or ""

    def __repr__(self) -> str:
        RefuseLater(self.default_factory is MISSING, "showing the `default_factory` of a field is not supported yet")
        return (f"Field(name={self.name!r},type={self.type!r},default={self.default!r},default_factory=MISSING,"
                f"init={self.init!r},repr={self.repr!r},hash={self.hash!r},compare={self.compare!r},"
                f"metadata={self.metadata!r},kw_only={self.kw_only!r},doc={self.doc!r},_field_type={self._kind})")

def _fields_in(table: dict[str, Field] | None) -> tuple[Field, ...]:
    if table is None:
        raise TypeError("must be called with a dataclass type or instance")
    return tuple([field for field in table.values() if field._kind == "_FIELD"])

# The compiler writes what this gives for each type, with the functions after the value.
def Converted[T, R](value: T) -> R: ...

def asdict[T, R](obj: T) -> R:
    return _asdict(obj)

def _asdict[T, R](value: T) -> R:
    return Converted(value, _asdict, _asdict_list, _asdict_row, _asdict_map, deepcopy)

def _asdict_list[T, R](value: list[T]) -> list[R]:
    return [_asdict(item) for item in value]

def _asdict_row[T, R](value: tuple[T, ...]) -> tuple[R, ...]:
    return tuple([_asdict(item) for item in value])

def _asdict_map[K, T, R](value: dict[K, T]) -> dict[K, R]:
    return {key: _asdict(item) for key, item in value.items()}

def astuple[T, R](obj: T) -> R:
    return _astuple(obj)

def _astuple[T, R](value: T) -> R:
    return Converted(value, _astuple, _astuple_list, _astuple_row, _astuple_map, deepcopy)

def _astuple_list[T, R](value: list[T]) -> list[R]:
    return [_astuple(item) for item in value]

def _astuple_row[T, R](value: tuple[T, ...]) -> tuple[R, ...]:
    return tuple([_astuple(item) for item in value])

def _astuple_map[K, T, R](value: dict[K, T]) -> dict[K, R]:
    return {key: _astuple(item) for key, item in value.items()}
