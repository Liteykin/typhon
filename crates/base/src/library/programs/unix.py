# Starts other programs and waits for them, as Unix does it.
import os
from builtins.environ import _environment
from builtins.system import _call, _exit_code, _failure

def LastFailure() -> int: ...
def ProcessStart(paths: str, arguments: str, folder: str, environment: str, numbers: str) -> int: ...

# The signal that ends a program for sure.
_KILL = 9

# Starts the program that `words` begins with, or another one with the same words. `ends` are the
# files for its input, output and errors, or -1 for those of this program. `wishes` has what only
# this kind of system knows.
def _launched(
    words: list[str], program: str, shell: bool, folder: str | None, env: dict[str, str] | None, ends: list[int], closes: bool,
    wishes: list[int],
) -> int:
    if shell:
        words = [program or "/bin/sh", "-c", *words]
    if not words:
        raise IndexError("list index out of range")
    program = program or words[0]
    for word in [*words, program, folder or ""]:
        if "\0" in word:
            raise ValueError("embedded null byte")
    paths = [program]
    if not os.path.dirname(program):
        paths = [os.path.join(place, program) for place in os.get_exec_path(env)]
    environment = _environment()
    if env is not None:
        for name in env:
            if "=" in name or not name:
                raise ValueError("illegal environment variable name")
        environment = "=" + "\0".join([f"{name}={env[name]}" for name in env])
    numbers = " ".join([str(number) for number in [*ends, int(closes), *wishes]])
    process = ProcessStart("\0".join(paths), "\0".join(words), "" if folder is None else "=" + folder, environment, numbers)
    if process < 0:
        # What fails before it looks for the folder or the program has nothing to do with a path.
        raise _failure(LastFailure(), repr(folder or "" if process == -2 else program) if process > -3 else "")
    return process

def _number_of(process: int) -> int:
    return process

# The code of a program that has ended, or nothing. If it has to, this waits for the end.
def _result_of(process: int, waits: bool) -> int | None:
    try:
        found = _call(6, process, 0 if waits else 1)
    except ChildProcessError:
        return 0
    return _exit_code(found % 4294967296) if found // 4294967296 == process else None

def _send(process: int, number: int) -> None:
    try:
        _call(4, process, number)
    except ProcessLookupError:
        pass
