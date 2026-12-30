from typing import Iterable, Protocol, Sequence, StrPath
def OsDetail(path: str, what: int) -> int: ...
def OsHere() -> str: ...
def OsLink(path: str) -> str: ...
def OsStat(path: str, follows: int) -> str: ...
def OsStatOpen(file: int) -> str: ...
def OsVariables() -> str: ...
def SysPlatform() -> str: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

curdir = "."
pardir = ".."
extsep = "."
sep = "/"
pathsep = ":"
defpath = "/bin:/usr/bin"
devnull = "/dev/null"
altsep: str | None = None
supports_unicode_filenames = SysPlatform() == "darwin"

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

def isabs(s: StrPath, /) -> bool:
    return s.startswith("/")

def normcase(s: StrPath, /) -> str:
    return s

def join(a: StrPath, /, *p: StrPath) -> str:
    path = a
    for part in p:
        if part.startswith("/") or not path:
            path = part
        elif path.endswith("/"):
            path += part
        else:
            path += "/" + part
    return path

def split(p: StrPath, /) -> tuple[str, str]:
    return dirname(p), basename(p)

def basename(p: StrPath, /) -> str:
    return p[p.rfind("/") + 1:]

def dirname(p: StrPath, /) -> str:
    head = p[:p.rfind("/") + 1]
    return head.rstrip("/") or head

def splitext(p: StrPath, /) -> tuple[str, str]:
    name = basename(p)
    dot = name.rfind(".")
    # Dots at the start belong to the name.
    if dot < 0 or not name[:dot].strip("."):
        return p, ""
    dot += len(p) - len(name)
    return p[:dot], p[dot:]

def normpath(path: StrPath) -> str:
    # Two of them at the start can mean something else than one.
    start = "" if not path.startswith("/") else "//" if path.startswith("//") and not path.startswith("///") else "/"
    parts: list[str] = []
    for part in path.split("/"):
        if part == ".." and (parts and parts[-1] != ".." or start):
            if parts:
                parts.pop()
        elif part and part != ".":
            parts.append(part)
    return start + "/".join(parts) or "."

def abspath(path: StrPath) -> str:
    return normpath(path if path.startswith("/") else join(OsHere(), path))

def relpath(path: StrPath, start: StrPath | None = None) -> str:
    if not path:
        raise ValueError("no path specified")
    here = [part for part in abspath("." if start is None else start).split("/") if part]
    there = [part for part in abspath(path).split("/") if part]
    same = 0
    while same < len(here) and same < len(there) and here[same] == there[same]:
        same += 1
    return "/".join([".."] * (len(here) - same) + there[same:]) or "."

def splitroot(p: StrPath, /) -> tuple[str, str, str]:
    rest = p.lstrip("/")
    size = len(p) - len(rest)
    # Two of them at the start can mean something else than one.
    size = 1 if size > 2 else size
    return "", p[:size], p[size:]

def splitdrive(p: StrPath, /) -> tuple[str, str]:
    return "", p

def samefile(f1: StrPath, f2: StrPath) -> bool:
    return OsStat(f1, 1).split()[1:3] == OsStat(f2, 1).split()[1:3]

def sameopenfile(fp1: int, fp2: int) -> bool:
    return OsStatOpen(fp1).split()[1:3] == OsStatOpen(fp2).split()[1:3]

class _Details(Protocol):
    st_ino: int
    st_dev: int

def samestat(s1: _Details, s2: _Details) -> bool:
    return s1.st_ino == s2.st_ino and s1.st_dev == s2.st_dev

def commonpath(paths: Iterable[str]) -> str:
    all = list(paths)
    if not all:
        raise ValueError("commonpath() arg is an empty iterable")
    start = "/" if all[0].startswith("/") else ""
    for path in all:
        if path.startswith("/") != (start == "/"):
            raise ValueError("Can't mix absolute and relative paths")
    parts = [[part for part in path.split("/") if part and part != "."] for path in all]
    first, last = min(parts), max(parts)
    same = 0
    while same < len(first) and first[same] == last[same]:
        same += 1
    return start + "/".join(first[:same])

def commonprefix(m: Iterable[str], /) -> str:
    all = list(m)
    if not all:
        return ""
    first, last = min(all), max(all)
    same = 0
    while same < len(first) and first[same] == last[same]:
        same += 1
    return first[:same]

def ismount(path: StrPath) -> bool:
    try:
        numbers = [int(number) for number in OsStat(path, 0).split(" ")]
        if numbers[0] & 0o170000 == 0o120000:
            return False
        above = [int(number) for number in OsStat(join(path, ".."), 0).split(" ")]
    except (OSError, ValueError):
        return False
    # The folder above is on another disk, or it is this one.
    return numbers[2] != above[2] or numbers[1] == above[1]

def isjunction(path: StrPath) -> bool:
    return False

def isdevdrive(path: StrPath) -> bool:
    return False

def expandvars(path: StrPath) -> str:
    result = ""
    at = 0
    while (sign := path.find("$", at)) >= 0:
        result += path[at:sign]
        at = sign + 1
        end = at
        if path.startswith("{", at):
            end = path.find("}", at) + 1
            name = path[at + 1:end - 1]
            if end == 0:
                break
        else:
            while end < len(path) and (path[end] == "_" or path[end].isascii() and path[end].isalnum()):
                end += 1
            name = path[at:end]
        result += _environ[name] if name in _environ else path[sign:end]
        at = end
    else:
        return result + path[at:]
    return result + path[sign:]

# What `realpath` lets pass, besides `True` and `False`.
class _Strict:
    def __init__(self, name: str) -> None:
        self._name = name

    def __repr__(self) -> str:
        return f"os.path.{self._name}"

ALLOW_MISSING = _Strict("ALLOW_MISSING")
ALL_BUT_LAST = _Strict("ALL_BUT_LAST")

# Follows all links. `None` in the list says that what comes next is a link that was followed.
def realpath(filename: StrPath, /, *, strict: bool | _Strict = False) -> str:
    rest: list[str | None] = [*reversed(filename.rstrip("/").split("/"))]
    count = len(rest)
    path = "/" if filename.startswith("/") else OsHere()
    seen: dict[str, str | None] = {}
    while count:
        name = rest.pop()
        if name is None:
            seen[rest.pop() or ""] = path
            continue
        count -= 1
        if not name or name == ".":
            continue
        if name == "..":
            path = path[:path.rfind("/")] or "/"
            continue
        step = (path if path != "/" else "") + "/" + name
        try:
            kind = int(OsStat(step, 0).split(" ", 1)[0]) & 0o170000
            if kind != 0o120000:
                if strict is not False and (count or filename.endswith("/")) and kind != 0o040000:
                    error = NotADirectoryError(f"[Errno 20] Not a directory: {step!r}")
                    error._args = "20, 'Not a directory'"
                    raise error
                path = step
                continue
            if step in seen:
                known = seen[step]
                if known is None and strict is not False:
                    OsStat(step, 1)
                path = step if known is None else known
                continue
            target = OsLink(step)
        except OSError as error:
            can_miss = strict is ALLOW_MISSING or strict is ALL_BUT_LAST and not count
            if strict is not False and not (can_miss and isinstance(error, FileNotFoundError)):
                raise
            path = step
            continue
        if target.startswith("/"):
            path = "/"
        seen[step] = None
        parts = target.split("/")
        rest += [step, None, *reversed(parts)]
        count += len(parts)
    return path

def expanduser(path: StrPath) -> str:
    if not path.startswith("~"):
        return path
    # Only the system knows where other users are.
    is_own = path[1:2] in ("", "/") and "HOME" in _environ
    RefuseLater(is_own, "only the folder of a user in `HOME` is known in this version")
    return _environ["HOME"].rstrip("/") + path[1:] or "/"


def _variables() -> dict[str, str]:
    found: dict[str, str] = {}
    for entry in OsVariables().split("\0"):
        name, sign, value = entry.partition("=")
        if sign:
            found.setdefault(name, value)
    return found

_environ: dict[str, str] = _variables()
_given = OsVariables()
# What `os.putenv` and `os.unsetenv` said about a variable, and what `os.environ` had for it.
_said: dict[str, tuple[str | None, str | None]] = {}

# The variables for another program: nothing if it gets the same ones as this one, or `=` and then
# all of them. What `os.environ` had since then counts more than what `os.putenv` said.
def _environment() -> str:
    all = [f"{name}={value}" for name, value in _environ.items() if name not in _said or _said[name][1] != value]
    all += [f"{name}={now}" for name, (now, had) in _said.items() if now is not None and _environ.get(name) == had]
    now = "\0".join(all)
    return "" if now == _given else "=" + now
