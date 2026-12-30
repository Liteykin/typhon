# Paths as Windows has them. Where a function needs a system, it asks the one that is there.
from builtins.environ import environ as _environ
from builtins.system import _failure
from genericpath import commonprefix
from genericpath import exists
from genericpath import getatime
from genericpath import getctime
from genericpath import getmtime
from genericpath import getsize
from genericpath import isdir
from genericpath import isfile
from genericpath import isjunction
from genericpath import islink
from genericpath import lexists
from genericpath import samefile
from genericpath import sameopenfile
from genericpath import samestat
from genericpath import ALLOW_MISSING
from genericpath import ALL_BUT_LAST
from genericpath import _Strict
from typing import Iterable, StrPath
def LastFailure() -> int: ...
def OsHere() -> str: ...
def OsLink(path: str) -> str: ...
def OsWhole(path: str, what: int) -> str: ...
def SysPlatform() -> str: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

curdir = "."
pardir = ".."
sep = "\\"
altsep = "/"
extsep = "."
pathsep = ";"
defpath = ".;C:\\bin"
devnull = "nul"
supports_unicode_filenames = True

_is_here = SysPlatform() == "win32"

# What `OsWhole` makes of a path, or nothing after a failure.
_FULL = 0
_FINAL = 1
_DISK = 2
_LAST_NAME = 3
_DEV_DRIVE = 5
_SMALL = 4

def normcase(s: StrPath, /) -> str:
    path = s.replace("/", "\\")
    if _is_here and not path.isascii():
        return "\0".join([OsWhole(part, _SMALL) for part in path.split("\0")])
    return path.lower()

# A drive is a letter with a colon, or the first two names after two separators.
def splitroot(p: StrPath, /) -> tuple[str, str, str]:
    size = _drive_size(p)
    root = size + 1 if p[size:size + 1] in ("\\", "/") else size
    return p[:size], p[size:root], p[root:]

# What `pathlib` asks for: the path without parts that say nothing, where the drive ends, and the
# text that is the same for equal paths.
def _cleaned(path: str) -> str:
    drive, root, rest = splitroot(path.replace("/", "\\"))
    if not root and drive.startswith("\\") and not drive.endswith("\\"):
        words = drive.split("\\")
        if len(words) == 6 or len(words) == 4 and words[2] not in "?.":
            root = "\\"
    parts = [part for part in rest.split("\\") if part and part != "."]
    if not drive and not root and parts and _drive_size(parts[0]):
        parts.insert(0, ".")
    return drive + root + "\\".join(parts) or "."

def _drive_size(path: str) -> int:
    path = path.replace("/", "\\")
    if path.startswith("\\\\"):
        server = path.find("\\", 8 if path[:8].upper() == "\\\\?\\UNC\\" else 2)
        share = path.find("\\", server + 1) if server >= 0 else -1
        return share if share >= 0 else len(path)
    return 2 if path[1:2] == ":" and path[0] != "\\" else 0

def _in_one_case(path: str) -> str:
    return path.lower()

def splitdrive(p: StrPath, /) -> tuple[str, str]:
    drive, root, rest = splitroot(p)
    return drive, root + rest

def isabs(s: StrPath, /) -> bool:
    start = s[:3].replace("/", "\\")
    return start.startswith("\\\\") or start[1:] == ":\\"

def join(path: StrPath, /, *paths: StrPath) -> str:
    drive, root, whole = splitroot(path)
    for part in paths:
        own_drive, own_root, rest = splitroot(part)
        if own_root:
            drive = own_drive or drive
            root, whole = own_root, rest
            continue
        if own_drive and own_drive != drive:
            if own_drive.lower() != drive.lower():
                drive, root, whole = own_drive, own_root, rest
                continue
            drive = own_drive
        if whole and whole[-1] not in "\\/":
            whole += "\\"
        whole += rest
    if whole and not root and drive and drive[-1] not in ":\\/":
        return drive + "\\" + whole
    return drive + root + whole

def _size_of_head(path: str) -> int:
    return max(path.rfind("\\"), path.rfind("/")) + 1

def split(p: StrPath, /) -> tuple[str, str]:
    drive, root, rest = splitroot(p)
    size = _size_of_head(rest)
    return drive + root + rest[:size].rstrip("\\/"), rest[size:]

def dirname(p: StrPath, /) -> str:
    return split(p)[0]

def basename(p: StrPath, /) -> str:
    return split(p)[1]

def splitext(p: StrPath, /) -> tuple[str, str]:
    start = _size_of_head(p)
    dot = p.rfind(".")
    # Dots at the start belong to the name.
    if dot < start or not p[start:dot].strip("."):
        return p, ""
    return p[:dot], p[dot:]

def normpath(path: StrPath) -> str:
    drive, root, rest = splitroot(path.replace("/", "\\"))
    parts: list[str] = []
    for part in rest.split("\\"):
        if part == ".." and (parts and parts[-1] != ".." or not parts and root):
            if parts:
                parts.pop()
        elif part and part != ".":
            parts.append(part)
    return drive + root + "\\".join(parts) or "."

def abspath(path: StrPath) -> str:
    if _is_here and "\0" not in path and (full := OsWhole(normpath(path), _FULL)):
        return full
    if isabs(path):
        return normpath(path)
    drive, root, rest = splitroot(path)
    if not _is_here or not drive and not root:
        return normpath(join(OsHere(), path))
    start = "" if "\0" in drive else OsWhole(drive + root, _FULL)
    return normpath(join(start, rest) if start else drive + "\\" + rest)

# The failures after which the rest of a path stays as it is written.
_ENDS_LINKS = (1, 2, 3, 5, 21, 32, 50, 67, 87, 4390, 4392, 4393)
_ENDS_PATHS = (1, 2, 3, 5, 21, 32, 50, 53, 65, 67, 87, 123, 161, 1005, 1920, 1921)
_IS_CLOSED = (1, 5, 32, 50, 87, 1920, 1921)
_NOT_FOUND = (2, 3, 15, 18, 53, 67, 161, 206)

# Whether the last failure, which was for this path, is one of these. Unless any of them is fine,
# those that don't say that there is no such file are exceptions.
def _is_known(path: str, known: tuple[int, ...], is_any_fine: bool) -> bool:
    number = -LastFailure()
    if not is_any_fine and number not in _NOT_FOUND:
        raise _failure(-number, repr(path))
    return number in known

# Where a link leads after all others, or `None` if nobody can say that.
def _end_of(path: str, is_any_fine: bool) -> str | None:
    seen: set[str] = set()
    while normcase(path) not in seen:
        seen.add(normcase(path))
        try:
            target = OsLink(path)
        except OSError:
            return path if _is_known(path, _ENDS_LINKS, is_any_fine) else None
        except ValueError:
            return path
        if not isabs(target):
            # Only for links it is known where such a path starts.
            if not islink(path):
                return path
            folder = dirname(path)
            final = OsWhole(folder, _FINAL)
            if not final and not _is_known(folder, _ENDS_LINKS, is_any_fine):
                return None
            target = normpath(join(final or folder, target))
        path = target
    return path

def _with(path: str, rest: str) -> str:
    return path + rest if path.endswith("\\") or not rest else path + "\\" + rest

# The path of as much as there is, and then what isn't there.
def _final_start(path: str, is_any_fine: bool) -> str:
    rest = ""
    while path:
        final = OsWhole(path, _FINAL)
        if final:
            return _with(final, rest)
        number = LastFailure()
        if not _is_known(path, _ENDS_PATHS, is_any_fine):
            raise _failure(number, repr(path))
        target = _end_of(path, is_any_fine)
        if target is not None and target != path:
            return _with(target, rest)
        # The folder knows the name of a file that can't be opened.
        name = OsWhole(path, _LAST_NAME) if -number in _IS_CLOSED else ""
        path, written = split(path)
        name = name or written
        if path and not name:
            return path + rest
        rest = _with(name, rest)
    return rest

def realpath(path: StrPath, /, *, strict: bool | _Strict = False) -> str:
    path = normpath(path)
    if not _is_here:
        return abspath(path)
    if normcase(path) == "nul":
        return "\\\\.\\NUL"
    is_long = path.startswith("\\\\?\\")
    if not is_long and not isabs(path):
        path = abspath(path)
    if "\0" in path:
        if strict is not False:
            raise OSError("_getfinalpathname: embedded null character in path")
        return normpath(path)
    final, number = OsWhole(path, _FINAL), 0
    if not final:
        number = LastFailure()
        is_lost = strict is ALL_BUT_LAST and not isdir(dirname(path))
        if strict is True or strict is not False and (is_lost or -number not in _NOT_FOUND):
            raise _failure(number, repr(path))
        final = _final_start(path, strict is False)
    if is_long or not final.startswith("\\\\?\\"):
        return final
    if final.startswith("\\\\?\\UNC\\"):
        short = "\\\\" + final[8:]
    elif final[5:7] == ":\\":
        short = final[4:]
    else:
        return final
    # It has to lead to the same file, or to none for the same reason.
    same = OsWhole(short, _FINAL)
    return short if same == final or not same and LastFailure() == number else final

def relpath(path: StrPath, start: StrPath | None = None) -> str:
    if not path:
        raise ValueError("no path specified")
    drive, _, rest = splitroot(abspath("." if start is None else start))
    own_drive, _, own_rest = splitroot(abspath(path))
    if normcase(drive) != normcase(own_drive):
        raise ValueError(f"path is on mount {own_drive!r}, start on mount {drive!r}")
    here = rest.split("\\") if rest else []
    there = own_rest.split("\\") if own_rest else []
    same = 0
    while same < len(here) and same < len(there) and normcase(here[same]) == normcase(there[same]):
        same += 1
    return "\\".join([".."] * (len(here) - same) + there[same:]) or "."

def _names_of(path: str) -> list[str]:
    return [name for name in path.split("\\") if name and name != "."]

def commonpath(paths: Iterable[str]) -> str:
    whole = [splitroot(path.replace("/", "\\")) for path in paths]
    if not whole:
        raise ValueError("commonpath() arg is an empty iterable")
    drive, root, rest = whole[0]
    if any(other[0].lower() != drive.lower() for other in whole):
        raise ValueError("Paths don't have the same drive")
    if any(other[1] != root for other in whole):
        raise ValueError(f"Can't mix {'absolute' if drive else 'rooted'} and {'relative' if drive else 'not-rooted'} paths")
    names = _names_of(rest)
    same = len(names)
    for other in whole:
        others = _names_of(other[2])
        at = 0
        while at < same and at < len(others) and others[at].lower() == names[at].lower():
            at += 1
        same = at
    return drive + root + "\\".join(names[:same])

def ismount(path: StrPath) -> bool:
    drive, root, rest = splitroot(abspath(path))
    if drive and drive[0] in "\\/":
        return not rest
    if root and not rest:
        return True
    if not _is_here:
        return False
    if "\0" in path:
        raise ValueError("_getvolumepathname: embedded null character in path")
    whole = abspath(path)
    disk = OsWhole(whole, _DISK)
    if not disk:
        raise _failure(LastFailure(), repr(whole))
    return whole.rstrip("\\/").casefold() == disk.rstrip("\\/").casefold()

def isdevdrive(path: StrPath) -> bool:
    if "\0" in path:
        raise ValueError("_path_isdevdrive: embedded null character in path")
    return _is_here and OsWhole(abspath(path), _DEV_DRIVE) != ""

_NUMBERS = "123456789\xb9\xb2\xb3"

def _is_reserved(name: str) -> bool:
    if name[-1:] in (".", " "):
        return name not in (".", "..")
    if any(letter < " " or letter in '"*:<>?|/\\' for letter in name):
        return True
    word = name.partition(".")[0].rstrip(" ").upper()
    is_port = len(word) == 4 and word[:3] in ("COM", "LPT") and word[3] in _NUMBERS
    return is_port or word in ("CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$")

def isreserved(path: StrPath) -> bool:
    return any(_is_reserved(name) for name in splitroot(path)[2].replace("/", "\\").split("\\"))

def expanduser(path: StrPath) -> str:
    if not path.startswith("~"):
        return path
    end = 1
    while end < len(path) and path[end] not in "\\/":
        end += 1
    user, rest = path[1:end], path[end:]
    home = _environ.get("USERPROFILE")
    if home is None:
        place = _environ.get("HOMEPATH")
        if place is None:
            return path
        home = join(_environ.get("HOMEDRIVE", ""), place)
    if user:
        own = _environ.get("USERNAME")
        if user != own:
            # Others are next to this one, if its folder has its name.
            if own != basename(home):
                return path
            home = join(dirname(home), user)
    return home + rest

def _is_of_name(letter: str) -> bool:
    return letter.isascii() and (letter.isalnum() or letter in "_-")

# Where the variable that starts at `at` ends, and its name, which is empty if there is none.
def _variable(path: str, at: int) -> tuple[int, str]:
    sign, second = path[at], path[at + 1:at + 2]
    if second == sign:
        return at + 2, sign
    if sign == "%" or second == "{":
        end = path.find("%" if sign == "%" else "}", at + 1)
        if end < 0:
            return len(path), ""
        return end + 1, path[at + 1 if sign == "%" else at + 2:end]
    end = at + 1
    while end < len(path) and _is_of_name(path[end]):
        end += 1
    return end, path[at + 1:end]

def expandvars(path: StrPath) -> str:
    found = ""
    at = 0
    while at < len(path):
        start = at
        if path[at] == "'":
            end = path.find("'", at + 1)
            at = end + 1 if end >= 0 else len(path)
            found += path[start:at]
        elif path[at] in "%$":
            at, name = _variable(path, at)
            is_sign = at == start + 2 and name == path[start]
            found += name if is_sign else _environ.get(name, path[start:at])
        else:
            found += path[at]
            at += 1
    return found
