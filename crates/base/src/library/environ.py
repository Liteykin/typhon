# The variables that this program was started with, which `os.environ` has, and those for other programs.
from builtins.abstract import _MutableMapping
from builtins.system import _failure
from typing import Iterator
def OsVariables() -> str: ...
def SysPlatform() -> str: ...

_ignores_case = SysPlatform() == "win32"

def _own_name(name: str) -> str:
    return name.upper() if _ignores_case else name

# What a list of variables says, with a zero between two of them.
def _variables(entries: str) -> dict[str, str]:
    found: dict[str, str] = {}
    for entry in entries.split("\0"):
        name, sign, value = entry.partition("=")
        if sign:
            found.setdefault(_own_name(name), value)
    return found

# Refuses what the system can't have as a variable.
def _check_variable(name: str, value: str) -> None:
    # Windows has names of its own that start with the sign.
    if "=" in name[int(_ignores_case):] or _ignores_case and not name:
        raise ValueError("illegal environment variable name")
    if "\0" in name or "\0" in value:
        raise ValueError("embedded null character" if _ignores_case else "embedded null byte")
    if not name:
        raise _failure(22)

class _Environ(_MutableMapping[str, str]):
    __module__ = "os"

    def __init__(self) -> None:
        self._data = _variables(OsVariables())

    def __getitem__(self, key: str) -> str:
        name = _own_name(key)
        if name not in self._data:
            raise KeyError(key)
        return self._data[name]

    def __setitem__(self, key: str, value: str) -> None:
        _check_variable(key, value)
        self._data[_own_name(key)] = value

    def __delitem__(self, key: str) -> None:
        name = _own_name(key)
        if name not in self._data:
            raise KeyError(key)
        del self._data[name]

    def __iter__(self) -> Iterator[str]:
        return iter(list(self._data))

    def __len__(self) -> int:
        return len(self._data)

    def __contains__(self, key: str) -> bool:
        return _own_name(key) in self._data

    def __repr__(self) -> str:
        return f"environ({self._data!r})"

    def copy(self) -> dict[str, str]:
        return self._data.copy()

    def __or__(self, other: dict[str, str]) -> dict[str, str]:
        return self._data | other

    def __ror__(self, other: dict[str, str]) -> dict[str, str]:
        return other | self._data

    def __ior__(self, other: dict[str, str]) -> _Environ:
        self.update(other)
        return self

environ = _Environ()
# What `os.putenv` and `os.unsetenv` said about a variable, and what `os.environ` had for it.
_said: dict[str, tuple[str | None, str | None]] = {}

def _say(name: str, value: str | None) -> None:
    if value is None and "=" in name and not _ignores_case:
        raise _failure(22)
    _check_variable(name, value or "")
    own = _own_name(name)
    _said[own] = value, environ.get(own)

# The variables for another program: nothing if it gets the same ones as this one, or `=` and then
# all of them. What `os.environ` had since then counts more than what `_say` got.
def _environment() -> str:
    given = OsVariables()
    now = [(name, value) for name, value in environ.items() if name not in _said or _said[name][1] != value]
    now += [(name, value) for name, (value, had) in _said.items() if value is not None and environ.get(name) == had]
    if _ignores_case:
        now = _as_windows(now, given.split("\0"))
    text = "\0".join([f"{name}={value}" for name, value in now])
    return "" if text == given else "=" + text

# The variables in the order that Windows wants. It keeps how a name was written at first, and
# setting one to an empty text takes it away.
def _as_windows(now: list[tuple[str, str]], given: list[str]) -> list[tuple[str, str]]:
    first = {name.upper(): name for name in [entry.partition("=")[0] for entry in given]}
    all = [(first.get(name, name), value) for name, value in now if value or f"{first.get(name, name)}=" in given]
    return sorted(all, key=lambda entry: entry[0].upper())

# Lets `os.environ` have what other programs get.
def _reload() -> None:
    now = _environment()
    if now:
        environ._data = _variables(now[1:])
        _said.clear()
