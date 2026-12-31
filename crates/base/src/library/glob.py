# Later: glob(dir_fd) iglob(dir_fd)
# All files whose paths fit a pattern.
from fnmatch import _fits, _pieces, _translate
from os import OsNames
from os.path import altsep, isdir, join, lexists, normcase, sep, split, splitdrive
from re import escape as _escaped
from typing import Iterator, Sequence, StrPath

def glob(pathname: str, *, root_dir: StrPath | None = None, recursive: bool = False,
         include_hidden: bool = False) -> list[str]:
    return list(iglob(pathname, root_dir=root_dir, recursive=recursive, include_hidden=include_hidden))

def iglob(pathname: str, *, root_dir: StrPath | None = None, recursive: bool = False,
          include_hidden: bool = False) -> Iterator[str]:
    is_first = not pathname or recursive and pathname.startswith("**")
    for path in _found(pathname, root_dir or "", recursive, include_hidden):
        # That is the folder itself.
        if path or not is_first:
            yield path
        is_first = False

def has_magic(s: str) -> bool:
    return "*" in s or "?" in s or "[" in s

def escape(pathname: str) -> str:
    drive, rest = splitdrive(pathname)
    return drive + "".join(["[" + letter + "]" if letter in "*?[" else letter for letter in rest])

def _join(folder: str, name: str) -> str:
    return join(folder, name) if folder and name else folder or name

def _found(path: str, root: str, recursive: bool, hidden: bool) -> Iterator[str]:
    if not has_magic(path):
        folder, name = split(path)
        whole = _join(root, path if name else folder)
        if lexists(whole) if name else isdir(whole):
            yield path
        return
    # The parts from the first one with something like a `*` on, the last one first.
    names: list[str] = []
    while has_magic(path):
        folder, name = split(path)
        names.append(name)
        # A drive can have a `?` too.
        if folder == path:
            break
        path = folder
    folders = [path]
    for name in reversed(names[1:]):
        folders = [path for folder in folders for path in _fitting(folder, name, root, recursive, True, hidden)]
    for folder in folders:
        yield from _fitting(folder, names[0], root, recursive, False, hidden)

# What fits one part of the pattern in a folder.
def _fitting(folder: str, name: str, root: str, recursive: bool, only_folders: bool, hidden: bool) -> Iterator[str]:
    here = _join(root, folder)
    if recursive and name == "**":
        if not here or isdir(here):
            yield join(folder, "")
        todo = _names(here, only_folders, hidden)[::-1]
        while todo:
            path = todo.pop()
            yield join(folder, path)
            todo += [join(path, inside) for inside in reversed(_names(_join(here, path), only_folders, hidden))]
    elif has_magic(name):
        pieces = _pieces(normcase(name))
        for other in _names(here, only_folders, hidden or name[0] == "."):
            if _fits(normcase(other), pieces):
                yield join(folder, other)
    elif lexists(_join(here, name)) if name else isdir(here):
        yield join(folder, name)

def _names(folder: str, only_folders: bool, hidden: bool) -> list[str]:
    try:
        names = OsNames(folder or ".", 1)
    except OSError:
        return []
    is_wanted = lambda name: name[0] == "d" or name[0] in "l?" and isdir(_join(folder, name[1:]))
    return [name[1:] for name in names.split("\0")
            if name and (hidden or name[1] != ".") and (not only_folders or is_wanted(name))]

# A regular expression for a pattern. `seps` are the letters between the parts of a path.
def translate(pat: str, *, recursive: bool = False, include_hidden: bool = False,
              seps: Sequence[str] | None = None) -> str:
    letters = list(seps) if seps else [sep] if altsep is None else [sep, altsep]
    escaped = "".join([_escaped(letter) for letter in letters])
    any_sep = f"[{escaped}]" if len(letters) > 1 else escaped
    other = f"[^{escaped}]"
    last = f"{other}+" if include_hidden else f"[^{escaped}.]{other}*"
    between = f"(?:.+{any_sep})?" if include_hidden else f"(?:{last}{any_sep})*"
    result = ""
    for letter in letters[1:]:
        pat = pat.replace(letter, letters[0])
    parts = pat.split(letters[0])
    for at, part in enumerate(parts):
        is_last = at == len(parts) - 1
        if part == "*":
            result += last if is_last else last + any_sep
        elif recursive and part == "**":
            if is_last:
                result += ".*" if include_hidden else f"{between}(?:{last})?"
            elif parts[at + 1] != "**":
                result += between
        else:
            if part and not include_hidden and part[0] in "*?":
                result += "(?!\\.)"
            result += "".join(_translate(part, f"{other}*", other)[0]) + ("" if is_last else any_sep)
    return f"(?s:{result})\\z"
