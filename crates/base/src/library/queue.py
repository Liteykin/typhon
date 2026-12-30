# Queues between threads. There is only one here so far, so whoever has to wait would do so forever.
from collections import deque
from heapq import heappop, heappush
from time import sleep
from typing import final

def RefuseLater(allowed: bool, text: str) -> None: ...

class Empty(Exception):
    __module__ = "_queue"

class Full(Exception): pass

class ShutDown(Exception): pass

class _Queue[T]:
    def __init__(self, maxsize: int = 0) -> None:
        self.maxsize = maxsize
        self.unfinished_tasks = 0
        self.is_shutdown = False

    def _put(self, item: T) -> None:
        raise NotImplementedError

    def _get(self) -> T:
        raise NotImplementedError

    def qsize(self) -> int:
        raise NotImplementedError

    def empty(self) -> bool:
        return self.qsize() == 0

    def full(self) -> bool:
        return 0 < self.maxsize <= self.qsize()

    def put(self, item: T, block: bool = True, timeout: float | None = None) -> None:
        if self.is_shutdown:
            raise ShutDown
        if self.full():
            if not block:
                raise Full
            RefuseLater(timeout is not None, "waiting for a place in a queue, which needs another thread, is not supported yet")
            _wait(timeout)
            raise Full
        if block and timeout is not None and timeout < 0 and self.maxsize > 0:
            raise ValueError("'timeout' must be a non-negative number")
        self._put(item)
        self.unfinished_tasks += 1

    def get(self, block: bool = True, timeout: float | None = None) -> T:
        if self.qsize() == 0:
            if self.is_shutdown:
                raise ShutDown
            if block:
                RefuseLater(timeout is not None, "waiting for an item in a queue, which needs another thread, is not supported yet")
                _wait(timeout)
            raise Empty
        if block and timeout is not None and timeout < 0:
            raise ValueError("'timeout' must be a non-negative number")
        return self._get()

    def put_nowait(self, item: T) -> None:
        self.put(item, False)

    def get_nowait(self) -> T:
        return self.get(False)

    def task_done(self) -> None:
        if self.unfinished_tasks <= 0:
            raise ValueError("task_done() called too many times")
        self.unfinished_tasks -= 1

    def join(self) -> None:
        RefuseLater(self.unfinished_tasks <= 0, "waiting for the work of another thread is not supported yet")

    def shutdown(self, immediate: bool = False) -> None:
        self.is_shutdown = True
        while immediate and self.qsize() > 0:
            self._get()
            if self.unfinished_tasks > 0:
                self.unfinished_tasks -= 1

def _wait(timeout: float | None) -> None:
    if timeout is not None:
        if timeout < 0:
            raise ValueError("'timeout' must be a non-negative number")
        sleep(timeout)

@final
class Queue[T](_Queue[T]):
    def __init__(self, maxsize: int = 0) -> None:
        super().__init__(maxsize)
        self.queue: deque[T] = deque()

    def _put(self, item: T) -> None:
        self.queue.append(item)

    def _get(self) -> T:
        return self.queue.popleft()

    def qsize(self) -> int:
        return len(self.queue)

@final
class LifoQueue[T](_Queue[T]):
    def __init__(self, maxsize: int = 0) -> None:
        super().__init__(maxsize)
        self.queue: list[T] = []

    def _put(self, item: T) -> None:
        self.queue.append(item)

    def _get(self) -> T:
        return self.queue.pop()

    def qsize(self) -> int:
        return len(self.queue)

@final
class PriorityQueue[T](_Queue[T]):
    def __init__(self, maxsize: int = 0) -> None:
        super().__init__(maxsize)
        self.queue: list[T] = []

    def _put(self, item: T) -> None:
        heappush(self.queue, item)

    def _get(self) -> T:
        return heappop(self.queue)

    def qsize(self) -> int:
        return len(self.queue)

# Without a limit, and without `join`.
@final
class SimpleQueue[T]:
    __module__ = "_queue"

    def __init__(self) -> None:
        self._items: deque[T] = deque()

    def qsize(self) -> int:
        return len(self._items)

    def empty(self) -> bool:
        return len(self._items) == 0

    def put(self, item: T, block: bool = True, timeout: float | None = None) -> None:
        self._items.append(item)

    def put_nowait(self, item: T) -> None:
        self._items.append(item)

    def get(self, block: bool = True, timeout: float | None = None) -> T:
        if len(self._items) == 0:
            if block:
                RefuseLater(timeout is not None, "waiting for an item in a queue, which needs another thread, is not supported yet")
                _wait(timeout)
            raise Empty
        return self._items.popleft()

    def get_nowait(self) -> T:
        return self.get(False)
