# What `shutil` does its own way on Windows.
from os.path import isjunction
def LastFailure() -> int: ...
def OsWhole(path: str, what: int) -> str: ...

def _remove_tree(top: StrPath, shown: str, onexc: _OnTreeError | None, ignore_errors: bool) -> None:
    def fail(function: Callable[[str], object], path: str, error: OSError) -> None:
        if ignore_errors:
            return
        if onexc is None:
            raise error
        onexc(function, path, error)

    def remove(function: Callable[[str], object], path: str) -> None:
        try:
            function(path)
        except FileNotFoundError:
            pass
        except OSError as error:
            fail(function, path, error)

    def pass_over(error: OSError) -> None:
        if not isinstance(error, FileNotFoundError):
            fail(os.scandir, error.filename or top, error)

    try:
        os.lstat(top)
    except OSError as error:
        fail(os.lstat, top, error)
        return
    if islink(top) or isjunction(top):
        fail(islink, top, OSError("Cannot call rmtree on a symbolic link"))
        return
    for folder, folders, files in os._walk(top, False, False, False, pass_over):
        for name in folders:
            remove(os.rmdir, join(folder, name))
        for name in files:
            remove(os.unlink, join(folder, name))
    remove(os.rmdir, top)

def disk_usage(path: StrPath) -> _ntuple_diskusage:
    if not (sizes := OsWhole(path, 6)):
        raise _failure(LastFailure())
    total, free = [int(size) for size in sizes.split(" ")]
    return _ntuple_diskusage(total, total - free, free)

# The files that a command can mean, which can leave out how their names end.
def _commands(name: str, mode: int) -> list[str]:
    ends = os.environ.get("PATHEXT") or ".COM;.EXE;.BAT;.CMD;.VBS;.JS;.WS;.MSC"
    ends = [end.rstrip(".") for end in ends.split(os.pathsep) if end]
    is_whole = not mode & os.X_OK or any([name.upper().endswith(end.upper()) for end in ends])
    return ([name] if is_whole else []) + [name + end for end in ends]

def _looks_here(mode: int) -> bool:
    return not mode & os.X_OK or "NoDefaultCurrentDirectoryInExePath" not in os.environ
