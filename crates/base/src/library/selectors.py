# Later: EpollSelector DevpollSelector
# Later on Windows: selectors
# Waits for one of many files, with the way of the system that suits best.
import sys
from builtins.system import _failure, _goes_on
from io import BufferedRandom
from select import POLLIN, POLLOUT, poll, select
from time import monotonic
from typing import Any, Iterator, NamedTuple

def FileAdopt(owner: BufferedRandom, handle: int) -> int: ...
def LastFailure() -> int: ...
def SystemCall(what: int, first: int, second: int) -> int: ...
def SystemQueue(what: int, queue: int, first: int, second: int, third: int) -> str: ...

EVENT_READ = 1
EVENT_WRITE = 2

class SelectorKey(NamedTuple):
    fileobj: Any
    fd: int
    events: int
    data: Any

def _number[F](file: F) -> int:
    if isinstance(file, int):
        number = int(file)
    elif isinstance(file, str):
        raise ValueError(f"Invalid file object: {file!r}")
    else:
        number = file.fileno()
    if number < 0:
        raise ValueError(f"Invalid file descriptor: {number}")
    return number

# What a selector looks at, by the files themselves.
class _SelectorMapping:
    __module__ = "selectors"

    def __init__(self, keys: dict[int, SelectorKey]) -> None:
        self._keys = keys

    def __len__(self) -> int:
        return len(self._keys)

    def _find[F](self, fileobj: F) -> SelectorKey:
        key = self._keys.get(_number(fileobj))
        if key is None:
            raise KeyError(f"{fileobj!r} is not registered")
        return key

    def __contains__(self, fileobj: Any) -> bool:
        return _number(fileobj) in self._keys

    def __getitem__(self, fileobj: Any) -> SelectorKey:
        return self._find(fileobj)

    def __iter__(self) -> Iterator[Any]:
        for key in self._keys.values():
            yield key.fileobj

    def values(self) -> list[SelectorKey]:
        return list(self._keys.values())

class BaseSelector:
    def __init__(self) -> None:
        self._keys: dict[int, SelectorKey] = {}
        self._is_closed = False

    def __enter__(self) -> "BaseSelector":
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()

    # What to look at in a file, before a change and after it.
    def _change(self, number: int, before: int, after: int) -> None:
        pass

    def register[F](self, fileobj: F, events: int, data: Any = None) -> SelectorKey:
        if not events or events & ~3:
            raise ValueError(f"Invalid events: {events!r}")
        key = SelectorKey(fileobj, _number(fileobj), events, data)
        if key.fd in self._keys:
            raise KeyError(f"{fileobj!r} (FD {key.fd}) is already registered")
        self._change(key.fd, 0, events)
        self._keys[key.fd] = key
        return key

    def unregister[F](self, fileobj: F) -> SelectorKey:
        key = self._keys.pop(_number(fileobj), None)
        if key is None:
            raise KeyError(f"{fileobj!r} is not registered")
        try:
            self._change(key.fd, key.events, 0)
        except OSError:
            # The file was closed before.
            pass
        return key

    def modify[F](self, fileobj: F, events: int, data: Any = None) -> SelectorKey:
        key = self._keys.get(_number(fileobj))
        if key is None:
            raise KeyError(f"{fileobj!r} is not registered")
        if events != key.events:
            self.unregister(fileobj)
            return self.register(fileobj, events, data)
        new = SelectorKey(key.fileobj, key.fd, events, data)
        self._keys[key.fd] = new
        return new

    def get_map(self) -> _SelectorMapping | None:
        return None if self._is_closed else _SelectorMapping(self._keys)

    def get_key[F](self, fileobj: F) -> SelectorKey:
        if self._is_closed:
            raise RuntimeError("Selector is closed")
        return _SelectorMapping(self._keys)._find(fileobj)

    def close(self) -> None:
        self._keys.clear()
        self._is_closed = True

    # The numbers of the files that are ready, and for what.
    def _wait(self, timeout: float | None) -> list[tuple[int, int]]:
        return []

    def select(self, timeout: float | None = None) -> list[tuple[SelectorKey, int]]:
        found = self._wait(timeout if timeout is None else max(timeout, 0.0))
        return [(self._keys[number], events & self._keys[number].events) for number, events in found if number in self._keys]

class SelectSelector(BaseSelector):
    def _wait(self, timeout: float | None) -> list[tuple[int, int]]:
        reads = [key.fd for key in self._keys.values() if key.events & EVENT_READ]
        writes = [key.fd for key in self._keys.values() if key.events & EVENT_WRITE]
        ready_reads, ready_writes, _ = select(reads, writes, [0][:0], timeout)
        found = [(number, (number in ready_reads) + 2 * (number in ready_writes)) for number in self._keys]
        return [one for one in found if one[1]]

class PollSelector(BaseSelector):
    def __init__(self) -> None:
        super().__init__()
        self._poll = poll()

    def _change(self, number: int, before: int, after: int) -> None:
        if after:
            self._poll.register(number, (POLLIN if after & 1 else 0) | (POLLOUT if after & 2 else 0))
        else:
            self._poll.unregister(number)

    def _wait(self, timeout: float | None) -> list[tuple[int, int]]:
        ready = self._poll.poll(None if timeout is None else timeout * 1000)
        return [(number, (events & ~POLLOUT != 0) + 2 * (events & ~POLLIN != 0)) for number, events in ready]

class KqueueSelector(BaseSelector):
    def __init__(self) -> None:
        super().__init__()
        # The file closes the queue when nobody holds this object any more.
        self._file = BufferedRandom(-1, "", "rb+")
        self._queue = int(SystemQueue(0, 0, 0, 0, 0))
        if self._queue < 0:
            raise _failure(LastFailure())
        self._file._number = FileAdopt(self._file, self._queue)
        SystemCall(24, self._queue, 1)

    def fileno(self) -> int:
        self._open()
        return self._queue

    def _open(self) -> None:
        if self._is_closed:
            raise ValueError("I/O operation on closed kqueue object")

    def close(self) -> None:
        super().close()
        self._file.close()

    def _change(self, number: int, before: int, after: int) -> None:
        if int(SystemQueue(1, self._queue, number, before, after)) < 0:
            raise _failure(LastFailure())

    def _wait(self, timeout: float | None) -> list[tuple[int, int]]:
        self._open()
        most = max(sum([key.events.bit_count() for key in self._keys.values()]), 1)
        end = monotonic() + (timeout or 0.0)
        while True:
            left = -1 if timeout is None else max(int((end - monotonic()) * 1e9), 0)
            answer = SystemQueue(2, self._queue, most, left, 0).split()
            if answer or LastFailure() == 0:
                break
            if not _goes_on():
                raise _failure(LastFailure())
        return [(int(answer[at]), int(answer[at + 1])) for at in range(0, len(answer), 2)]

DefaultSelector = KqueueSelector
