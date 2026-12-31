# What the paths of all systems have in common.
from typing import Iterable, Protocol, StrPath
def OsDetail(path: str, what: int) -> int: ...
def OsStat(path: str, follows: int) -> str: ...
def OsStatOpen(file: int) -> str: ...

def exists(path: StrPath) -> bool:
    return OsDetail(path, 0) != 0

def lexists(path: StrPath) -> bool:
    return OsDetail(path, 3) != 0

def isfile(path: StrPath) -> bool:
    return OsDetail(path, 0) == 0o100000

def isdir(s: StrPath, /) -> bool:
    return OsDetail(s, 0) == 0o040000

def islink(path: StrPath) -> bool:
    return OsDetail(path, 3) == 0o120000

def getsize(filename: StrPath, /) -> int:
    return OsDetail(filename, 1)

def getmtime(filename: StrPath, /) -> float:
    return _seconds(OsDetail(filename, 2))

def getatime(filename: StrPath, /) -> float:
    return _seconds(OsDetail(filename, 4))

def getctime(filename: StrPath, /) -> float:
    return _seconds(OsDetail(filename, 5))

def _seconds(nanoseconds: int) -> float:
    return nanoseconds // 1_000_000_000 + 1e-9 * (nanoseconds % 1_000_000_000)

def samefile(f1: StrPath, f2: StrPath) -> bool:
    return OsStat(f1, 1).split()[1:3] == OsStat(f2, 1).split()[1:3]

def sameopenfile(fp1: int, fp2: int) -> bool:
    return OsStatOpen(fp1).split()[1:3] == OsStatOpen(fp2).split()[1:3]

class _Details(Protocol):
    st_ino: int
    st_dev: int

def samestat(s1: _Details, s2: _Details) -> bool:
    return s1.st_ino == s2.st_ino and s1.st_dev == s2.st_dev

def commonprefix(m: Iterable[str], /) -> str:
    all = list(m)
    if not all:
        return ""
    first, last = min(all), max(all)
    same = 0
    while same < len(first) and first[same] == last[same]:
        same += 1
    return first[:same]

def isjunction(path: StrPath) -> bool:
    return OsDetail(path, 5) != 0

def isdevdrive(path: StrPath) -> bool:
    return False

# What `realpath` lets pass, besides `True` and `False`.
class _Strict:
    def __init__(self, name: str) -> None:
        self._name = name

    def __repr__(self) -> str:
        return f"os.path.{self._name}"

ALLOW_MISSING = _Strict("ALLOW_MISSING")
ALL_BUT_LAST = _Strict("ALL_BUT_LAST")
