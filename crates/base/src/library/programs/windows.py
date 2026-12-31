# Starts other programs and waits for them, as Windows does it.
import os
from builtins.environ import _environment
from builtins.system import _call, _failure

def LastFailure() -> int: ...
def ProcessStart(paths: str, arguments: str, folder: str, environment: str, numbers: str) -> int: ...

# The signal that ends a program for sure.
_KILL = 15

# The program for a command of the shell.
def _shell() -> str:
    found = os.environ.get("ComSpec", "")
    if not found:
        found = os.path.join(os.environ.get("SystemRoot", ""), "System32", "cmd.exe")
        if not os.path.isabs(found):
            raise FileNotFoundError("shell not found: neither %ComSpec% nor %SystemRoot% is set")
    return found

# These variables for another program. Letters in names have no case.
def _environment_of(env: dict[str, str]) -> str:
    kept: dict[str, tuple[str, str]] = {}
    for name in env:
        value = env[name]
        if "\0" in name or "\0" in value:
            raise ValueError("embedded null character")
        if not name or "=" in name[1:]:
            raise ValueError("illegal environment variable name")
        kept[name.upper()] = name, value
    return "=" + "\0".join([f"{kept[name][0]}={kept[name][1]}" for name in sorted(kept)])

# Starts a program with a command, which is the only one of the `words`. `ends` are the files for its
# input, output and errors, or -1 for those of this program. `wishes` has the flags for how the
# system makes it, those for how it starts, and how it shows its window.
def _launched(
    words: list[str], program: str, shell: bool, folder: str | None, env: dict[str, str] | None, ends: list[int], closes: bool,
    wishes: list[int],
) -> int:
    command = words[0]
    made, how, show = wishes
    if shell:
        # The window stays hidden.
        how, show = how | 1, 0
        shown = program or _shell()
        if os.path.isabs(shown):
            program = shown
        command = f'{shown} /c "{command}"'
    for text in (program, command, folder or ""):
        if "\0" in text:
            raise ValueError("embedded null character")
    numbers = " ".join([str(number) for number in [*ends, int(closes), made, how, show]])
    environment = _environment() if env is None else _environment_of(env)
    process = ProcessStart(program, command, "" if folder is None else "=" + folder, environment, numbers)
    if process < 0:
        raise _failure(LastFailure())
    return process

def _number_of(process: int) -> int:
    return _call(52, process)

# The code of a program that has ended, or nothing. If it has to, this waits for the end.
def _result_of(process: int, waits: bool) -> int | None:
    code = _call(51, process, -1 if waits else 0)
    if code > 0xFFFFFFFF:
        return None
    _call(54, process)
    return code

def _send(process: int, number: int) -> None:
    if number == 15:
        try:
            _call(53, process, 1)
        except PermissionError:
            # The system also says that if the program has just ended.
            if _call(51, process, 0) > 0xFFFFFFFF:
                raise
    elif number == 0 or number == 1:
        _call(4, _number_of(process), number)
    else:
        raise ValueError(f"Unsupported signal: {number}")
