# The values that context variables have, for `contextvars` and `asyncio`.
from typing import Any, Callable

class _Held:
    def __init__(self) -> None:
        pass

class Context:
    __module__ = "_contextvars"

    def __init__(self) -> None:
        # By the number of the variable.
        self._values: dict[int, _Held] = {}
        self._is_entered = False

    def __len__(self) -> int:
        return len(self._values)

    def copy(self) -> "Context":
        new = Context()
        new._values = self._values.copy()
        return new

    def run[**P, T](self, callable: Callable[P, T], *args: P.args, **kwargs: P.kwargs) -> T:
        if self._is_entered or self is _now:
            raise RuntimeError("cannot enter context: it is already entered")
        self._is_entered = True
        before = _enter(self)
        try:
            return callable(*args, **kwargs)
        finally:
            _enter(before)
            self._is_entered = False

_now = Context()
_is_used = False

# Without any variables, one context is enough.
def _use_contexts() -> bool:
    global _is_used
    _is_used = True
    return True

def _current() -> Context:
    return _now

def _copied() -> Context:
    return _now.copy() if _is_used else _now

# Returns the context that was there before.
def _enter(context: Context) -> Context:
    global _now
    before = _now
    _now = context
    return before
