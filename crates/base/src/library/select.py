# Later: epoll kevent kqueue EPOLLERR EPOLLET EPOLLHUP EPOLLIN EPOLLONESHOT EPOLLOUT EPOLLPRI EPOLLRDHUP
# Later on Windows: select
# Which of many files are ready.
import sys
from builtins.system import _failure, _goes_on, _poll
from errno import EBADF
from time import monotonic
from typing import Iterable

def LastFailure() -> int: ...
def SystemSelect(files: str, microseconds: int) -> str: ...

POLLIN = 1
POLLPRI = 2
POLLOUT = 4
POLLERR = 8
POLLHUP = 16
POLLNVAL = 32
POLLRDNORM = 64
POLLRDBAND = 128
POLLWRNORM = 4 if sys.platform == "darwin" else 256
POLLWRBAND = 256 if sys.platform == "darwin" else 512
PIPE_BUF = 512 if sys.platform == "darwin" else 4096

error = OSError

def _number[F](file: F) -> int:
    number = int(file) if isinstance(file, int) else file.fileno()
    if number < 0:
        raise ValueError(f"file descriptor cannot be a negative integer ({number})")
    return number

def _numbers[F](files: list[F]) -> list[int]:
    numbers = [_number(file) for file in files]
    if max(numbers, default=0) >= 1024:
        raise ValueError("filedescriptor out of range in select()")
    return numbers

def _ready[F](files: list[F], numbers: list[int], event: int, found: dict[int, int]) -> list[F]:
    return [file for file, number in zip(files, numbers) if found.get(number, 0) & event]

def select[R, W, X](
    rlist: Iterable[R], wlist: Iterable[W], xlist: Iterable[X], timeout: float | None = None, /
) -> tuple[list[R], list[W], list[X]]:
    if timeout is not None and timeout < 0:
        raise ValueError("timeout must be non-negative")
    reads, writes, others = list(rlist), list(wlist), list(xlist)
    its_reads, its_writes, its_others = _numbers(reads), _numbers(writes), _numbers(others)
    wanted: dict[int, int] = {}
    for numbers, event in ((its_reads, 1), (its_writes, 2), (its_others, 4)):
        for number in numbers:
            wanted[number] = wanted.get(number, 0) | event
    text = " ".join([f"{number} {events}" for number, events in wanted.items()])
    end = monotonic() + (timeout or 0.0)
    while True:
        left = -1 if timeout is None else max(int((end - monotonic()) * 1000000), 0)
        answer = SystemSelect(text, left).split()
        if answer or LastFailure() == 0:
            break
        if not _goes_on():
            raise _failure(LastFailure())
    found = {int(answer[at]): int(answer[at + 1]) for at in range(0, len(answer), 2)}
    return _ready(reads, its_reads, 1, found), _ready(writes, its_writes, 2, found), _ready(others, its_others, 4, found)

class poll:
    __module__ = "select"

    def __init__(self) -> None:
        self._files: dict[int, int] = {}

    def register[F](self, fd: F, eventmask: int = 7, /) -> None:
        self._files[_number(fd)] = eventmask

    def modify[F](self, fd: F, eventmask: int, /) -> None:
        number = _number(fd)
        if number not in self._files:
            raise _failure(2)
        self._files[number] = eventmask

    def unregister[F](self, fd: F, /) -> None:
        del self._files[_number(fd)]

    # The time is in milliseconds.
    def poll(self, timeout: float | None = None, /) -> list[tuple[int, int]]:
        text = " ".join([f"{number} {events}" for number, events in self._files.items()])
        waits = timeout is None or timeout < 0
        end = monotonic() + (timeout or 0.0) / 1000
        while True:
            left = max((end - monotonic()) * 1000, 0.0)
            whole = -1 if waits else int(left) + (left % 1 > 0)
            answers = _poll(text, whole)
            if answers or not waits and monotonic() >= end:
                break
        return [(number, int(events)) for number, events in zip(self._files, answers) if events != "0"]
