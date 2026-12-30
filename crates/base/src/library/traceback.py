# Later: FrameSummary StackSummary TracebackException clear_frames extract_stack extract_tb format_list format_stack print_last print_list print_stack walk_stack walk_tb format_exception_only(show_group)
# What Python says about exceptions.
import sys
from io import TextIOBase
from types import TracebackType

def ErrorLine(error: BaseException) -> str: ...
def ErrorNotes(error: BaseException) -> str: ...
def ErrorTrace(error: BaseException) -> str: ...

_CAUSE = "\nThe above exception was the direct cause of the following exception:\n\n"
_CONTEXT = "\nDuring handling of the above exception, another exception occurred:\n\n"

def _is_in(error: BaseException, seen: list[BaseException]) -> bool:
    for other in seen:
        if other is error:
            return True
    return False

def format_exception_only(exc: BaseException | None, /) -> list[str]:
    return ["NoneType: None\n"] if exc is None else _last(exc)

# The line with the text of an exception, and its notes.
def _last(error: BaseException) -> list[str]:
    return [ErrorLine(error)] + [line + "\n" for line in ErrorNotes(error).split("\n")[:-1]]

def format_exception(exc: BaseException | None, /, *, limit: int | None = None, chain: bool = True) -> list[str]:
    if exc is None:
        return ["NoneType: None\n"]
    # Each exception with what it follows, the last one first.
    followed: list[tuple[BaseException, str]] = []
    seen: list[BaseException] = [exc]
    error = exc
    while True:
        cause, context = error._cause, error._context
        if cause is not None and not _is_in(cause, seen):
            followed.append((error, _CAUSE))
            error = cause
        elif cause is None and context is not None and not error._is_quiet and not _is_in(context, seen):
            followed.append((error, _CONTEXT))
            error = context
        else:
            followed.append((error, ""))
            break
        seen.append(error)
    result: list[str] = []
    before = ""
    for error, link in reversed(followed):
        whole = ErrorTrace(error)
        last = _last(error)
        if chain or error is exc:
            if chain and link:
                result.append(link)
            result.extend(_entries(whole[len(before) + len(link):len(whole) - len("".join(last))], limit))
            result.extend(last)
        before = whole
    return result

# The first line of a traceback, and the lines of each call.
def _entries(text: str, limit: int | None) -> list[str]:
    entries: list[str] = []
    for line in text.splitlines(True):
        if line.startswith("    ") and entries:
            entries[-1] += line
        else:
            entries.append(line)
    if limit is None or len(entries) == 0:
        return entries
    calls: list[str] = []
    for entry in entries[1:]:
        if entry.startswith("  [Previous line repeated "):
            calls.extend([calls[-1]] * int(entry.split()[3]))
        else:
            calls.append(entry)
    return entries[:1] + _limited(calls, limit)

# As many calls as somebody wants to see, where many equal ones are only counted.
def _limited(calls: list[str], limit: int | None) -> list[str]:
    if limit is not None:
        calls = calls[:limit] if limit >= 0 else calls[limit:]
    result: list[str] = []
    last = ""
    count = 0
    for call in calls:
        first = call.partition("\n")[0]
        if first != last:
            result.extend(_repeated(count))
            last = first
            count = 0
        count += 1
        if count <= 3:
            result.append(call)
    return result + _repeated(count)

def _repeated(count: int) -> list[str]:
    more = count - 3
    return [f"  [Previous line repeated {more} more time{'s' if more > 1 else ''}]\n"] if more > 0 else []

def format_tb(tb: TracebackType | None, limit: int | None = None) -> list[str]:
    calls: list[str] = []
    while tb is not None:
        calls.append(tb._shown_call)
        tb = tb.tb_next
    return _limited(calls, limit)

def print_tb(tb: TracebackType | None, limit: int | None = None, file: TextIOBase | None = None) -> None:
    (file or sys.stderr).write("".join(format_tb(tb, limit)))

# An exception with another traceback than its own.
def _format_of_three(
    value: BaseException | None, tb: TracebackType | None, limit: int | None = None, chain: bool = True
) -> list[str]:
    result: list[str] = []
    if value is not None and chain:
        whole = format_exception(value, limit=limit)
        result = whole[:len(whole) - len(format_exception(value, limit=limit, chain=False))]
    if tb is not None:
        result.append("Traceback (most recent call last):\n")
        result.extend(format_tb(tb, limit))
    return result + format_exception_only(value)

def _print_of_three(
    value: BaseException | None, tb: TracebackType | None, limit: int | None = None, file: TextIOBase | None = None,
    chain: bool = True
) -> None:
    (file or sys.stderr).write("".join(_format_of_three(value, tb, limit, chain)))

def print_exception(
    exc: BaseException | None, /, *, limit: int | None = None, file: TextIOBase | None = None, chain: bool = True
) -> None:
    (file or sys.stderr).write("".join(format_exception(exc, limit=limit, chain=chain)))

def format_exc(limit: int | None = None, chain: bool = True) -> str:
    return "".join(format_exception(sys.exception(), limit=limit, chain=chain))

def print_exc(limit: int | None = None, file: TextIOBase | None = None, chain: bool = True) -> None:
    print_exception(sys.exception(), limit=limit, file=file, chain=chain)
