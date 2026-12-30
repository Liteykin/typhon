# Paths as Windows has them. Where a function needs a system, it asks the one that is there.
from os.path import _environ, abspath as _abspath
from os.path import commonprefix
from os.path import exists
from os.path import getatime
from os.path import getctime
from os.path import getmtime
from os.path import getsize
from os.path import isdevdrive
from os.path import isdir
from os.path import isfile
from os.path import isjunction
from os.path import islink
from os.path import lexists
from os.path import samefile
from os.path import sameopenfile
from os.path import samestat
from os.path import ALLOW_MISSING
from os.path import ALL_BUT_LAST
from os.path import _Strict
from typing import Iterable, StrPath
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

def normcase(s: StrPath, /) -> str:
    return s.replace("/", "\\").lower()

# A drive is a letter with a colon, or the first two names after two separators.
def splitroot(p: StrPath, /) -> tuple[str, str, str]:
    path = p.replace("/", "\\")
    size = 0
    if path.startswith("\\\\"):
        server = path.find("\\", 8 if path[:8].upper() == "\\\\?\\UNC\\" else 2)
        share = path.find("\\", server + 1) if server >= 0 else -1
        size = share if share >= 0 else len(p)
    elif path[1:2] == ":" and path[0] != "\\":
        size = 2
    root = size + 1 if path[size:size + 1] == "\\" else size
    return p[:size], p[size:root], p[root:]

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
    return normpath(path if isabs(path) else join(_abspath("."), path))

def realpath(path: StrPath, /, *, strict: bool | _Strict = False) -> str:
    return abspath(path)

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
    return root != "" and not rest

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
    if "USERPROFILE" in _environ:
        home = _environ["USERPROFILE"]
    elif "HOMEPATH" in _environ:
        home = join(_environ.get("HOMEDRIVE", ""), _environ["HOMEPATH"])
    else:
        return path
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
