# Later: FrameType.f_back FrameType.f_builtins FrameType.f_code FrameType.f_globals FrameType.f_lasti FrameType.f_lineno FrameType.f_locals FrameType.f_trace FrameType.clear
# Calls of the system for the other modules here, with the right exception for each failure.
from errno import EAGAIN, EALREADY, ECONNABORTED, ECONNREFUSED, ECONNRESET, EINPROGRESS, ESHUTDOWN, ETIMEDOUT
from io import TextIOWrapper

def LastFailure() -> int: ...
def SystemCall(what: int, first: int, second: int) -> int: ...
def SystemRead(file: int, size: int) -> bytes: ...
def SystemPoll(files: str, milliseconds: int) -> str: ...
def SystemControl(is_device: int, file: int, what: int, argument: int) -> int: ...
def SystemRecord(what: int, first: int, second: int, data: bytes) -> bytes: ...
def SystemText(what: int, number: int) -> str: ...
def SystemUser(what: int, name: str, number: int) -> str: ...
def SystemWrite[B: (bytes, bytearray)](file: int, data: B, start: int) -> int: ...

_CLOSE = 0
_COPY = 1
_PUT = 2
_PIPE = 3
_KILL = 4
_KILL_GROUP = 5
_WAIT = 6

# What a number for a failure means as an exception. `about` comes after its text. Those of Windows
# itself are below 0, and each of them stands for one of C.
def _failure(number: int, about: str = "", other_text: str = "") -> OSError:
    text = other_text or SystemText(0, number)
    shown = f"[Errno {number}] {text}" if number >= 0 else f"[WinError {-number}] {text}"
    message = shown + (f": {about}" if about else "")
    # Without a path, a number of Windows is one of the arguments.
    more = f", None, {-number}, None" if number < 0 and not about else ""
    if number < 0:
        number = SystemCall(39, number, 0)
    error = OSError(message)
    if number == 1 or number == 13:
        error = PermissionError(message)
    elif number == 2:
        error = FileNotFoundError(message)
    elif number == 3:
        error = ProcessLookupError(message)
    elif number == 4:
        error = InterruptedError(message)
    elif number == 10:
        error = ChildProcessError(message)
    elif number == 17:
        error = FileExistsError(message)
    elif number == 20:
        error = NotADirectoryError(message)
    elif number == 21:
        error = IsADirectoryError(message)
    elif number == 32:
        error = BrokenPipeError(message)
    elif number > 34 or number == EAGAIN:
        error = _failure_of_system(number, message)
    error._args = f"{number}, {text!r}{more}"
    return error

# Those whose numbers aren't the same everywhere.
def _failure_of_system(number: int, message: str) -> OSError:
    if number == EAGAIN or number == EALREADY or number == EINPROGRESS:
        return BlockingIOError(message)
    if number == ECONNREFUSED:
        return ConnectionRefusedError(message)
    if number == ECONNRESET:
        return ConnectionResetError(message)
    if number == ECONNABORTED:
        return ConnectionAbortedError(message)
    if number == ESHUTDOWN:
        return BrokenPipeError(message)
    if number == ETIMEDOUT or number == 138:
        return TimeoutError(message)
    return OSError(message)

# Somebody who wants to know when a signal has ended a call early. The call goes on after that.
class _Waker:
    def wake(self) -> None: pass

_wakers: list[_Waker] = []

def _wake() -> None:
    for waker in _wakers:
        waker.wake()

# Whether the last call has to be made again.
def _goes_on() -> bool:
    is_early = LastFailure() == 4
    if is_early:
        _wake()
    return is_early

def _call(what: int, first: int = 0, second: int = 0) -> int:
    while (result := SystemCall(what, first, second)) < 0:
        if not _goes_on():
            raise _failure(LastFailure())
    return result

# Makes a pipe. Only Windows asks how much it has to hold, where 0 stands for as much as usual.
def _pipe(room: int = 0) -> tuple[int, int]:
    files = _call(_PIPE, room)
    return files % 4294967296, files // 4294967296

def _read_part(file: int, size: int) -> bytes:
    while not (data := SystemRead(file, size)) and LastFailure() != 0:
        if not _goes_on():
            raise _failure(LastFailure())
    return data

# Waits until something can be done with one of these files, or that long.
def _poll(files: str, milliseconds: int) -> list[str]:
    _wake()
    answers = SystemPoll(files, milliseconds).split()
    if not answers and LastFailure() != 0:
        if not _goes_on():
            raise _failure(LastFailure())
    return answers

def _write_part(file: int, data: bytes, start: int = 0) -> int:
    while (count := SystemWrite(file, data, start)) < 0:
        if not _goes_on():
            raise _failure(LastFailure())
    return count

# The code of a program by what the system says about its end.
def _exit_code(status: int) -> int:
    if status % 128 == 0:
        return status // 256 % 256
    return -(status % 128)

# The number of an open file, which can also be given itself.
def _number_of_file(file: int | TextIOWrapper) -> int:
    if isinstance(file, TextIOWrapper):
        return file.fileno()
    if file < 0:
        raise ValueError(f"file descriptor cannot be a negative integer ({file})")
    return file

# The name of this computer. Windows says nothing else here.
def _own_name() -> str:
    found = SystemText(4, 0).split("\0")
    return found[1] if len(found) > 1 else found[0]

# The bytes of a record of the system, after it read or changed something.
def _record(what: int, first: int, second: int = 0, data: bytes = b"") -> bytes:
    while not (found := SystemRecord(what, first, second, data)):
        if not _goes_on():
            raise _failure(LastFailure())
    return found

# A call that runs. Only functions for signals get one.
class FrameType:
    pass
