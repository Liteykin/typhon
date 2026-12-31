# Later: SIGCLD SIGPOLL SIGPWR SIGRTMAX SIGRTMIN SIGSTKFLT struct_siginfo sigwaitinfo sigtimedwait pidfd_send_signal
# Later on Windows: set_wakeup_fd
# macOS: SIGEMT SIGINFO
# Windows: CTRL_BREAK_EVENT CTRL_C_EVENT SIGBREAK
# Unix: ITIMER_PROF ITIMER_REAL ITIMER_VIRTUAL ItimerError SIGALRM SIGBUS SIGCHLD SIGCLD SIGCONT SIGHUP SIGIO SIGIOT SIGKILL SIGPIPE SIGPOLL SIGPROF SIGPWR SIGQUIT SIGRTMAX SIGRTMIN SIGSTKFLT SIGSTOP SIGSYS SIGTRAP SIGTSTP SIGTTIN SIGTTOU SIGURG SIGUSR1 SIGUSR2 SIGVTALRM SIGWINCH SIGXCPU SIGXFSZ SIG_BLOCK SIG_SETMASK SIG_UNBLOCK Sigmasks alarm getitimer pause pidfd_send_signal pthread_kill pthread_sigmask setitimer siginterrupt sigpending sigtimedwait sigwait sigwaitinfo struct_siginfo
# Signals, and functions for them. A function runs at the next start of a loop, or while the program waits.
from builtins.signals import CTRL_BREAK_EVENT, CTRL_C_EVENT, SIGBREAK, NSIG, Sigmasks, Signals, SIGABRT, SIGALRM, SIGBUS, SIGCHLD, SIGCONT, SIGEMT, SIGFPE, SIGHUP, SIGILL, SIGINFO, SIGINT, SIGIO, SIGIOT, SIGKILL, SIGPIPE, SIGPROF, SIGQUIT, SIGSEGV, SIGSTOP, SIGSYS, SIGTERM, SIGTRAP, SIGTSTP, SIGTTIN, SIGTTOU, SIGURG, SIGUSR1, SIGUSR2, SIGVTALRM, SIGWINCH, SIGXCPU, SIGXFSZ
from builtins.system import FrameType, _Waker, _call, _record, _wakers, SystemText, LastFailure, SystemCall, _failure, _write_part
from enum import IntEnum
from sys import platform, stderr
from typing import Any, Callable, Iterable

def RefuseLater(allowed: bool, text: str) -> None: ...
def SignalCatch(number: int, action: int) -> int: ...
def SignalNext() -> int: ...

class Handlers(IntEnum):
    SIG_DFL = 0
    SIG_IGN = 1

SIG_DFL = Handlers.SIG_DFL
SIG_IGN = Handlers.SIG_IGN
SIG_BLOCK = Sigmasks.SIG_BLOCK
SIG_UNBLOCK = Sigmasks.SIG_UNBLOCK
SIG_SETMASK = Sigmasks.SIG_SETMASK

ITIMER_REAL = 0
ITIMER_VIRTUAL = 1
ITIMER_PROF = 2

class ItimerError(OSError): pass

type _Function = Callable[[int, FrameType | None], Any]

def _check_number(number: int) -> None:
    if not 1 <= number < NSIG:
        raise ValueError("signal number out of range")

def default_int_handler(signalnum: int, frame: FrameType | None, /) -> None:
    raise KeyboardInterrupt

class _Runner(_Waker):
    def wake(self) -> None:
        _run_handlers()

def _run_handlers() -> None:
    while number := SignalNext():
        _run_handler(number)

def _run_handler(number: int) -> None:
    if _wakeup.file != -1:
        _wakeup.tell(number)
    handler = _handlers.get(number)
    if handler is not None:
        handler(number, FrameType())

# A file that gets the number of each signal, for programs that wait for files.
class _Wakeup:
    def __init__(self) -> None:
        self.file = -1
        self.warns = True

    def tell(self, number: int) -> None:
        try:
            _write_part(self.file, bytes([number]))
        except OSError as error:
            if self.warns or not isinstance(error, BlockingIOError):
                print("Exception ignored when trying to write to the signal wakeup fd:", file=stderr)
                print(f"{type(error).__name__}: {error}", file=stderr)

_wakeup = _Wakeup()

def set_wakeup_fd(fd: int, /, *, warn_on_full_buffer: bool = True) -> int:
    if fd != -1 and not _call(20, fd, 3) & (4 if platform == "darwin" else 2048):
        raise ValueError(f"the fd {fd} must be in non-blocking mode")
    old = _wakeup.file
    _wakeup.file, _wakeup.warns = fd, warn_on_full_buffer
    return old

# Python starts with a function of its own for this one, unless somebody wants it to be ignored.
def _first_handlers() -> dict[int, _Function]:
    _wakers.append(_Runner())
    if SignalCatch(SIGINT, 3) != 0:
        return {}
    SignalCatch(SIGINT, 2)
    return {2: default_int_handler}

_handlers = _first_handlers()

def getsignal(signalnum: int, /) -> _Function | Handlers | None:
    _check_number(signalnum)
    function = _handlers.get(signalnum)
    if function is not None:
        return function
    # Python always ignores these two.
    if signalnum in (SIGPIPE, SIGXFSZ) and signalnum not in _usual:
        return SIG_IGN
    return Handlers(max(SignalCatch(signalnum, 3), 0))

# What Python ignores and this program doesn't.
_usual: set[int] = set()

def signal(signalnum: int, handler: _Function | int | None, /) -> _Function | Handlers | None:
    _check_number(signalnum)
    old = getsignal(signalnum)
    if handler is None or isinstance(handler, int):
        if handler is None or handler not in (0, 1):
            raise TypeError("signal handler must be signal.SIG_IGN, signal.SIG_DFL, or a callable object")
        _catch(signalnum, int(handler))
        _handlers.pop(signalnum, None)
    else:
        is_fault = signalnum in (SIGSEGV, SIGBUS, SIGILL, SIGFPE, SIGTRAP)
        RefuseLater(not is_fault, "a function for a signal about a fault in the program is not supported yet")
        _catch(signalnum, 2)
        _handlers[signalnum] = handler
    _usual.add(signalnum)
    return old

def _catch(number: int, action: int) -> None:
    if SignalCatch(number, action) < 0:
        error = LastFailure()
        failure = OSError(f"[Errno {error}] {SystemText(0, error)}")
        failure._args = f"{error}, {SystemText(0, error)!r}"
        raise failure

def siginterrupt(signalnum: int, flag: bool, /) -> None:
    _check_number(signalnum)

def raise_signal(signalnum: int, /) -> None:
    _call(36, signalnum)
    _run_handlers()

# There is only one thread.
def pthread_kill(thread_id: int, signalnum: int, /) -> None:
    if thread_id != _call(37):
        raise _failure(3)
    raise_signal(signalnum)

def pause() -> None:
    SystemCall(35, 0, 0)
    _run_handlers()

def alarm(seconds: int, /) -> int:
    return _call(31, seconds)

def _timer(what: int, which: int, data: bytes) -> tuple[float, float]:
    try:
        found = _record(what, which, 0, data)
    except OSError as error:
        failure = ItimerError(str(error))
        failure._args = error._args
        raise failure from None
    parts = [int.from_bytes(found[at:at + 8], "little") + int.from_bytes(found[at + 8:at + 12], "little") / 1e6 for at in (16, 0)]
    return parts[0], parts[1]

def setitimer(which: int, seconds: float, interval: float = 0.0, /) -> tuple[float, float]:
    data = b""
    for moment in (interval, seconds):
        micros = _rounded_up(moment)
        data += (micros // 1000000).to_bytes(8, "little", signed=True) + (micros % 1000000).to_bytes(8, "little")
    return _timer(8, which, data)

def _rounded_up(seconds: float) -> int:
    micros = int(seconds * 1e6)
    return micros + 1 if micros < seconds * 1e6 else micros

def getitimer(which: int, /) -> tuple[float, float]:
    return _timer(7, which, b"")

def valid_signals() -> set[Signals]:
    return {number for number in Signals if number.name.startswith("SIG")}

def strsignal(signalnum: int, /) -> str | None:
    _check_number(signalnum)
    return SystemText(1, signalnum) or None

def _signals(data: bytes) -> set[Signals]:
    bits = int.from_bytes(data[:8], "little")
    return {number for number in Signals if bits >> number - 1 & 1}

def _bits[S: (int, Signals)](signals: Iterable[S]) -> bytes:
    bits = 0
    for number in signals:
        if not 1 <= number < NSIG:
            raise ValueError(f"signal number {number} out of range [1; {NSIG - 1}]")
        bits |= 1 << number - 1
    return bits.to_bytes(128, "little")

def pthread_sigmask[S: (int, Signals)](how: int, mask: Iterable[S], /) -> set[Signals]:
    old = _signals(_record(9, how, 0, _bits(mask)))
    _run_handlers()
    return old

def sigpending() -> set[Signals]:
    return _signals(_record(10, 0))

def sigwait[S: (int, Signals)](sigset: Iterable[S], /) -> Signals:
    return Signals(int.from_bytes(_record(11, 0, 0, _bits(sigset))[:4], "little"))
