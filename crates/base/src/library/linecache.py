# Later: cache
# Lines of files, by their number.
from io import TextIOWrapper, open
from typing import Any, StrPath

_files: dict[str, list[str]] = {}

def getlines(filename: StrPath, module_globals: dict[str, Any] | None = None) -> list[str]:
    return _files[filename] if filename in _files else updatecache(filename)

def updatecache(filename: StrPath, module_globals: dict[str, Any] | None = None) -> list[str]:
    _files.pop(filename, None)
    lines: list[str] = []
    try:
        with open(filename, encoding="utf-8") as file:
            lines = file.readlines()
    except (OSError, UnicodeDecodeError):
        return []
    if not lines:
        lines.append("\n")
    elif not lines[-1].endswith("\n"):
        lines[-1] += "\n"
    _files[filename] = lines
    return lines

# No module has something that could load its code again.
def lazycache(filename: str, module_globals: dict[str, Any]) -> bool:
    return False

def getline(filename: StrPath, lineno: int, module_globals: dict[str, Any] | None = None) -> str:
    lines = getlines(filename)
    return lines[lineno - 1] if 1 <= lineno <= len(lines) else ""

def clearcache() -> None:
    _files.clear()

def checkcache(filename: str | None = None) -> None:
    if filename is None:
        _files.clear()
    else:
        _files.pop(filename, None)
