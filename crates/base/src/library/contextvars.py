# Later: Context.get Context.items Context.keys Context.values Token.MISSING
# Variables whose value depends on the task that asks.
from builtins.contexts import Context, _Held, _current, _use_contexts
from typing import final

def RefuseLater(allowed: bool, text: str) -> None: ...

_uses_contexts = _use_contexts()
_count = 0

@final
class _HeldValue[T](_Held):
    def __init__(self, value: T) -> None:
        self.value = value

@final
class ContextVar[T]:
    __module__ = "_contextvars"

    def __init__(self, name: str, /, *, _defaults: list[T]) -> None:
        global _count
        _count += 1 if _uses_contexts else 0
        self._number = _count
        self._name = name
        self._defaults = _defaults

    @property
    def name(self) -> str:
        return self._name

    def _held(self) -> _HeldValue[T] | None:
        held = _current()._values.get(self._number)
        return held if isinstance(held, _HeldValue) else None

    def get(self) -> T:
        held = self._held()
        if held is not None:
            return held.value
        if self._defaults:
            return self._defaults[0]
        raise LookupError(f"<ContextVar name={self._name!r}>")

    def get[D](self, default: D, /) -> T | D:
        held = self._held()
        return default if held is None else held.value

    def set(self, value: T, /) -> "Token[T]":
        old = self._held()
        context = _current()
        context._values[self._number] = _HeldValue(value)
        return Token(self, old, context)

    def reset(self, token: "Token[T]", /) -> None:
        if token._is_used:
            raise RuntimeError(f"<Token used var=<ContextVar name={self._name!r}>> has already been used once")
        if token._var is not self:
            raise ValueError(f"<Token var=<ContextVar name={token._var._name!r}>> was created by a different ContextVar")
        context = _current()
        if token._context is not context:
            raise ValueError(f"<Token var=<ContextVar name={self._name!r}>> was created in a different Context")
        token._is_used = True
        if token._old is None:
            context._values.pop(self._number, None)
        else:
            context._values[self._number] = token._old

def ContextVar[T](name: str, /) -> ContextVar[T]:
    return ContextVar(name, _defaults=[])

def ContextVar[T](name: str, /, *, default: T) -> ContextVar[T]:
    return ContextVar(name, _defaults=[default])

@final
class Token[T]:
    __module__ = "_contextvars"

    def __init__(self, _var: ContextVar[T], _old: _HeldValue[T] | None, _context: Context) -> None:
        self._var = _var
        self._old = _old
        self._context = _context
        self._is_used = False

    def __enter__(self) -> "Token[T]":
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self._var.reset(self)

    @property
    def var(self) -> ContextVar[T]:
        return self._var

    @property
    def old_value(self) -> T:
        old = self._old
        RefuseLater(old is not None, "`old_value` of a variable that had no value is not supported yet")
        if old is None:
            raise LookupError
        return old.value

def copy_context() -> Context:
    return _current().copy()
