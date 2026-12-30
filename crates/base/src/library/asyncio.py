# Later: AbstractEventLoopPolicy AbstractServer BaseEventLoop BaseProtocol BaseTransport BufferedProtocol DatagramProtocol DatagramTransport EventLoop FrameCallGraphEntry FutureCallGraph IncompleteReadError LimitOverrunError Protocol ReadTransport SelectorEventLoop SendfileNotAvailableError Server StreamReader StreamReaderProtocol StreamWriter SubprocessProtocol SubprocessTransport Transport WriteTransport capture_call_graph create_eager_task_factory create_subprocess_exec create_subprocess_shell eager_task_factory format_call_graph future_add_to_awaited_by future_discard_from_awaited_by get_event_loop_policy iscoroutinefunction open_connection open_unix_connection print_call_graph run_coroutine_threadsafe set_event_loop_policy start_server start_unix_server subprocess to_thread wrap_future Handle.get_context TimerHandle.get_context Future.remove_done_callback Task.get_context Task.get_stack Task.print_stack Task.remove_done_callback TaskGroup.cancel AbstractEventLoop.add_reader AbstractEventLoop.add_signal_handler AbstractEventLoop.add_writer AbstractEventLoop.call_exception_handler AbstractEventLoop.connect_accepted_socket AbstractEventLoop.connect_read_pipe AbstractEventLoop.connect_write_pipe AbstractEventLoop.create_connection AbstractEventLoop.create_datagram_endpoint AbstractEventLoop.create_server AbstractEventLoop.create_unix_connection AbstractEventLoop.create_unix_server AbstractEventLoop.default_exception_handler AbstractEventLoop.get_exception_handler AbstractEventLoop.get_task_factory AbstractEventLoop.getaddrinfo AbstractEventLoop.getnameinfo AbstractEventLoop.remove_reader AbstractEventLoop.remove_signal_handler AbstractEventLoop.remove_writer AbstractEventLoop.run_in_executor AbstractEventLoop.sendfile AbstractEventLoop.set_default_executor AbstractEventLoop.set_exception_handler AbstractEventLoop.set_task_factory AbstractEventLoop.sock_accept AbstractEventLoop.sock_connect AbstractEventLoop.sock_recv AbstractEventLoop.sock_recv_into AbstractEventLoop.sock_recvfrom AbstractEventLoop.sock_recvfrom_into AbstractEventLoop.sock_sendall AbstractEventLoop.sock_sendfile AbstractEventLoop.sock_sendto AbstractEventLoop.start_tls AbstractEventLoop.subprocess_exec AbstractEventLoop.subprocess_shell Task(context) Task(eager_start) all_tasks(loop) current_task(loop) run(context)
# Tasks, and the loop that goes from one to the next. Everything that has to run waits in one
# queue, and each of its rounds takes only what was there when it began.
import math
import time
from builtins import TimeoutError, _closers
from builtins.contexts import _copied, _enter
from collections import deque
from heapq import heapify, heappop, heappush
from typing import Any, Awaitable, Callable, Coroutine, Iterable, Literal, Protocol, _Wait, final

def Blank[T]() -> T: ...
def RefuseLater(allowed: bool, text: str) -> None: ...
def Complain(text: str) -> None: ...
def ErrorTrace(error: BaseException) -> str: ...

class CancelledError(BaseException):
    __module__ = "asyncio.exceptions"

class InvalidStateError(Exception):
    __module__ = "asyncio.exceptions"

class BrokenBarrierError(RuntimeError):
    __module__ = "asyncio.exceptions"

# ---- The loop ----

# A function that the loop calls once.
class Handle(_Wait):
    __module__ = "asyncio.events"

    def __init__(self, callback: Callable[[], object]) -> None:
        self._callback = callback
        self._is_off = False
        self._context = _copied()

    def cancel(self) -> None:
        self._is_off = True

    def cancelled(self) -> bool:
        return self._is_off

    def _run(self) -> None:
        if self._is_off:
            return
        before = _enter(self._context)
        try:
            self._callback()
        except (SystemExit, KeyboardInterrupt):
            raise
        except BaseException as error:
            _report("Exception in callback", error)
        finally:
            _enter(before)

@final
class TimerHandle(Handle):
    __module__ = "asyncio.events"

    def __init__(self, when: float, callback: Callable[[], object], loop: "AbstractEventLoop") -> None:
        super().__init__(callback)
        self._when = when
        self._loop = loop
        self._is_waiting = True

    def when(self) -> float:
        return self._when

    def cancel(self) -> None:
        if not self._is_off and self._is_waiting:
            self._loop._off += 1
        self._is_off = True

    def __lt__(self, other: "TimerHandle") -> bool:
        return self._when < other._when

def _report(what: str, error: BaseException) -> None:
    Complain(f"{what}\n{ErrorTrace(error).rstrip()}")

@final
class AbstractEventLoop:
    __module__ = "asyncio.events"

    def __init__(self) -> None:
        self._ready: deque[_Wait] = deque()
        self._timers: list[TimerHandle] = []
        # How many of them were cancelled.
        self._off = 0
        self._tasks: dict[int, _AnyTask] = {}
        self._task: _AnyTask | None = None
        self._count = 0
        self._is_stopping = False
        self._is_running = False
        self._is_closed = False
        self._debug = False

    def time(self) -> float:
        return time.monotonic()

    def is_running(self) -> bool:
        return self._is_running

    def is_closed(self) -> bool:
        return self._is_closed

    def stop(self) -> None:
        self._is_stopping = True

    def close(self) -> None:
        if self._is_running:
            raise RuntimeError("Cannot close a running event loop")
        self._is_closed = True
        self._ready.clear()
        self._timers.clear()

    def get_debug(self) -> bool:
        return self._debug

    def set_debug(self, enabled: bool) -> None:
        self._debug = enabled

    # The library closes what is left when it goes away, and there are no other threads.
    async def shutdown_asyncgens(self) -> None:
        pass

    async def shutdown_default_executor(self, timeout: float | None = None) -> None:
        pass

    def _check(self) -> None:
        if self._is_closed:
            raise RuntimeError("Event loop is closed")

    def call_soon(self, callback: Callable[[], object], /) -> Handle:
        self._check()
        handle = Handle(callback)
        self._ready.append(handle)
        return handle

    def call_soon[A](self, callback: Callable[[A], object], a: A, /) -> Handle:
        return self.call_soon(lambda: callback(a))

    def call_soon[A, B](self, callback: Callable[[A, B], object], a: A, b: B, /) -> Handle:
        return self.call_soon(lambda: callback(a, b))

    def call_soon[A, B, C](self, callback: Callable[[A, B, C], object], a: A, b: B, c: C, /) -> Handle:
        return self.call_soon(lambda: callback(a, b, c))

    # There is only one thread.
    def call_soon_threadsafe(self, callback: Callable[[], object], /) -> Handle:
        return self.call_soon(callback)

    def call_soon_threadsafe[A](self, callback: Callable[[A], object], a: A, /) -> Handle:
        return self.call_soon(callback, a)

    def call_later(self, delay: float, callback: Callable[[], object], /) -> TimerHandle:
        return self.call_at(self.time() + delay, callback)

    def call_later[A](self, delay: float, callback: Callable[[A], object], a: A, /) -> TimerHandle:
        return self.call_at(self.time() + delay, lambda: callback(a))

    def call_later[A, B](self, delay: float, callback: Callable[[A, B], object], a: A, b: B, /) -> TimerHandle:
        return self.call_at(self.time() + delay, lambda: callback(a, b))

    def call_later[A, B, C](
            self, delay: float, callback: Callable[[A, B, C], object], a: A, b: B, c: C, /) -> TimerHandle:
        return self.call_at(self.time() + delay, lambda: callback(a, b, c))

    def call_at(self, when: float, callback: Callable[[], object], /) -> TimerHandle:
        self._check()
        timer = TimerHandle(when, callback, self)
        heappush(self._timers, timer)
        return timer

    def call_at[A](self, when: float, callback: Callable[[A], object], a: A, /) -> TimerHandle:
        return self.call_at(when, lambda: callback(a))

    def call_at[A, B](self, when: float, callback: Callable[[A, B], object], a: A, b: B, /) -> TimerHandle:
        return self.call_at(when, lambda: callback(a, b))

    def create_task[T](self, coro: Coroutine[Any, Any, T], *, name: str | None = None) -> "Task[T]":
        self._check()
        return Task(coro, loop=self, name=name)

    def create_future[T](self) -> "Future[T]":
        return Future(loop=self)

    def run_forever(self) -> None:
        global _running
        self._check()
        if self._is_running:
            raise RuntimeError("This event loop is already running")
        if _running is not None:
            raise RuntimeError("Cannot run the event loop while another loop is running")
        self._is_running = True
        _running = self
        _closers.append(self._close_later)
        try:
            while True:
                self._run_once()
                if self._is_stopping:
                    break
        finally:
            self._is_stopping = False
            self._is_running = False
            _running = None
            _closers.pop()

    # What is left to do for an asynchronous generator that nobody needs any more.
    def _close_later(self, closing: Coroutine[Any, Any, None]) -> None:
        self.call_soon(lambda: self.create_task(closing))

    def run_until_complete[T](self, future: Awaitable[T]) -> T:
        self._check()
        if self._is_running:
            raise RuntimeError("This event loop is already running")
        if _running is not None:
            raise RuntimeError("Cannot run the event loop while another loop is running")
        is_new = not isinstance(future, Future)
        done = ensure_future(future, loop=self)
        stop = _Stop(self, done)
        done._add_waiter(stop)
        try:
            self.run_forever()
        except BaseException:
            if is_new and done.done() and not done.cancelled():
                done.exception()
            raise
        finally:
            done._drop_waiter(stop)
        if done._must_wait():
            raise RuntimeError("Event loop stopped before Future completed.")
        return done.result()

    def _run_once(self) -> None:
        self._forget_timers()
        if len(self._ready) == 0 and not self._is_stopping:
            # Without a timer, nothing is ever going to happen.
            delay = self._timers[0]._when - self.time() if len(self._timers) > 0 else 86400.0
            if delay > 0.0:
                time.sleep(min(delay, 86400.0))
        if len(self._timers) > 0:
            now = self.time()
            end = now + max(4.166666666666666e-08, math.ulp(now))
            while len(self._timers) > 0 and self._timers[0]._when < end:
                timer = heappop(self._timers)
                timer._is_waiting = False
                self._ready.append(timer)
        for _ in range(len(self._ready)):
            self._ready.popleft()._run()

    # Those that were cancelled wait for their turn, unless there are too many of them.
    def _forget_timers(self) -> None:
        count = len(self._timers)
        if count > 100 and self._off / count > 0.5:
            for timer in self._timers:
                timer._is_waiting = not timer._is_off
            self._timers = [timer for timer in self._timers if not timer._is_off]
            heapify(self._timers)
            self._off = 0
        else:
            while len(self._timers) > 0 and self._timers[0]._is_off:
                self._off -= 1
                heappop(self._timers)._is_waiting = False

# Ends the loop once a future is done.
@final
class _Stop(_Wait):
    def __init__(self, loop: AbstractEventLoop, future: _Wait) -> None:
        self._loop = loop
        self._future = future

    def _run(self) -> None:
        error = self._future._problem()
        if not isinstance(error, (SystemExit, KeyboardInterrupt)):
            self._loop.stop()

_running: AbstractEventLoop | None = None
_current: AbstractEventLoop | None = None

def get_running_loop() -> AbstractEventLoop:
    if _running is None:
        raise RuntimeError("no running event loop")
    return _running

def get_event_loop() -> AbstractEventLoop:
    if _running is not None:
        return _running
    if _current is None:
        raise RuntimeError("There is no current event loop in thread 'MainThread'.")
    return _current

def new_event_loop() -> AbstractEventLoop:
    return AbstractEventLoop()

def set_event_loop(loop: AbstractEventLoop | None) -> None:
    global _current
    _current = loop

# ---- Futures ----

_PENDING = 0
_CANCELLED = 1
_FINISHED = 2

class Future[T](Awaitable[T]):
    __module__ = "_asyncio"

    def __init__(self, *, loop: AbstractEventLoop | None = None) -> None:
        self._stage = _PENDING
        self._answer: T = Blank()
        self._error: BaseException | None = None
        # Whether nobody knows about the exception.
        self._is_unseen = False
        self._loop = loop if loop is not None else get_event_loop()
        self._waiters: list[_Wait] = []
        self._message: str | None = None

    def __repr__(self) -> str:
        RefuseLater(False, "the text of a future or task is not supported yet")
        return ""

    def get_loop(self) -> AbstractEventLoop:
        return self._loop

    def done(self) -> bool:
        return self._stage != _PENDING

    def cancelled(self) -> bool:
        return self._stage == _CANCELLED

    def result(self) -> T:
        if self._stage == _FINISHED:
            if self._error is not None:
                self._is_unseen = False
                raise self._error
            return self._answer
        if self._stage == _CANCELLED:
            raise self._cancelled_error()
        raise InvalidStateError("Result is not set.")

    def exception(self) -> BaseException | None:
        if self._stage == _CANCELLED:
            raise self._cancelled_error()
        if self._stage == _PENDING:
            raise InvalidStateError("Exception is not set.")
        self._is_unseen = False
        return self._error

    def set_result(self, result: T, /) -> None:
        if self._stage != _PENDING:
            raise InvalidStateError("invalid state")
        self._finish(result)

    def set_exception(self, exception: BaseException, /) -> None:
        if self._stage != _PENDING:
            raise InvalidStateError("invalid state")
        self._fail(exception)

    def cancel(self, msg: str | None = None) -> bool:
        if self._stage != _PENDING:
            return False
        self._finish_cancelled(msg)
        return True

    def add_done_callback(self, fn: "Callable[[Future[T]], object]", /) -> None:
        self._add_waiter(_Callback(self, fn))

    def _finish(self, result: T) -> None:
        self._answer = result
        self._stage = _FINISHED
        self._schedule()

    def _fail(self, error: BaseException) -> None:
        self._error = error
        self._is_unseen = True
        self._stage = _FINISHED
        self._schedule()

    def _finish_cancelled(self, message: str | None) -> None:
        self._stage = _CANCELLED
        self._message = message
        self._schedule()

    def _schedule(self) -> None:
        for waiter in self._waiters:
            self._loop._ready.append(waiter)
        self._waiters.clear()

    # The first one is the exception that a task ended with, if there was one.
    def _cancelled_error(self) -> BaseException:
        error = self._error
        if error is not None:
            self._error = None
            return error
        return CancelledError() if self._message is None else CancelledError(self._message)

    def _must_wait(self) -> bool:
        return self._stage == _PENDING

    # What it gives to whoever waited for it, so it is done.
    def _value(self) -> T:
        if self._stage == _CANCELLED:
            raise self._cancelled_error()
        if self._error is not None:
            self._is_unseen = False
            raise self._error
        return self._answer

    def _outcome(self) -> T | BaseException:
        if self._stage == _CANCELLED:
            return CancelledError("" if self._message is None else self._message)
        if self._error is not None:
            self._is_unseen = False
            return self._error
        return self._answer

    def _add_waiter(self, waiter: _Wait) -> None:
        if self._stage == _PENDING:
            self._waiters.append(waiter)
        else:
            self._loop._ready.append(waiter)

    def _drop_waiter(self, waiter: _Wait) -> None:
        for index in range(len(self._waiters)):
            if self._waiters[index] is waiter:
                del self._waiters[index]
                break

    def _problem(self) -> BaseException | None:
        self._is_unseen = False
        return self._cancelled_error() if self._stage == _CANCELLED else self._error

    def _is_future(self) -> bool:
        return True

    def _was_cancelled(self) -> bool:
        return self._stage == _CANCELLED

    def _cancel(self, message: str | None) -> bool:
        return self.cancel(message)

    def _give_up(self) -> None:
        if self._is_unseen and self._error is not None:
            Complain(f"{type(self).__name__} exception was never retrieved\n{ErrorTrace(self._error).rstrip()}")

@final
class _Callback[F: _Wait](_Wait):
    def __init__(self, future: F, callback: Callable[[F], object]) -> None:
        self._future = future
        self._callback = callback
        self._context = _copied()

    def _run(self) -> None:
        before = _enter(self._context)
        try:
            self._callback(self._future)
        except (SystemExit, KeyboardInterrupt):
            raise
        except BaseException as error:
            _report("Exception in callback", error)
        finally:
            _enter(before)

def isfuture(obj: object) -> bool:
    return isinstance(obj, _Wait) and obj._is_future()

def iscoroutine(obj: object) -> bool:
    return isinstance(obj, _Wait) and obj._is_coroutine()

# ---- Tasks ----

# A task, whatever it returns.
class _AnyTask(Protocol):
    def get_name(self) -> str: ...
    def set_name(self, value: str, /) -> None: ...
    def done(self) -> bool: ...
    def cancelled(self) -> bool: ...
    def cancel(self, msg: str | None = None) -> bool: ...
    def cancelling(self) -> int: ...
    def uncancel(self) -> int: ...
    def exception(self) -> BaseException | None: ...
    def _add_waiter(self, waiter: _Wait) -> None: ...

_names = 0

@final
class Task[T](Future[T]):
    __module__ = "_asyncio"

    def __init__(self, coro: Coroutine[Any, Any, T], *, loop: AbstractEventLoop | None = None,
                 name: str | None = None) -> None:
        global _names
        super().__init__(loop=loop)
        if name is None:
            _names += 1
            name = f"Task-{_names}"
        self._name: str = name
        self._coro = coro
        self._must_cancel = False
        self._requests = 0
        self._waits_for: _Wait | None = None
        self._loop._count += 1
        self._number = self._loop._count
        self._context = _copied()
        self._loop._tasks[self._number] = self
        self._loop._ready.append(self)

    def add_done_callback(self, fn: "Callable[[Task[T]], object]", /) -> None:
        self._add_waiter(_Callback(self, fn))

    def get_name(self) -> str:
        return self._name

    def set_name(self, value: str, /) -> None:
        self._name = value

    def get_coro(self) -> Coroutine[Any, Any, T]:
        return self._coro

    def set_result(self, result: T, /) -> None:
        raise RuntimeError("Task does not support set_result operation")

    def set_exception(self, exception: BaseException, /) -> None:
        raise RuntimeError("Task does not support set_exception operation")

    def cancel(self, msg: str | None = None) -> bool:
        if self._stage != _PENDING:
            return False
        self._requests += 1
        waits_for = self._waits_for
        if waits_for is not None and waits_for._cancel(msg):
            return True
        self._must_cancel = True
        self._message = msg
        return True

    def cancelling(self) -> int:
        return self._requests

    def uncancel(self) -> int:
        if self._requests > 0:
            self._requests -= 1
            if self._requests == 0:
                self._must_cancel = False
        return self._requests

    def _run(self) -> None:
        before = self._waits_for
        error = before._problem() if before is not None else None
        if self._must_cancel:
            if not isinstance(error, CancelledError):
                error = self._cancelled_error()
            self._must_cancel = False
        self._waits_for = None
        around = self._loop._task
        self._loop._task = self
        context = _enter(self._context)
        try:
            self._step(error)
        finally:
            self._loop._task = around
            _enter(context)

    def _step(self, error: BaseException | None) -> None:
        coro = self._coro
        try:
            waits_for = coro._send(error)
        except CancelledError as problem:
            self._leave()
            self._error = problem
            self._finish_cancelled(None)
            return
        except (KeyboardInterrupt, SystemExit) as problem:
            self._leave()
            self._fail(problem)
            raise
        except BaseException as problem:
            self._leave()
            self._fail(problem)
            return
        if coro._is_over():
            self._leave()
            if self._must_cancel:
                self._must_cancel = False
                self._finish_cancelled(self._message)
            else:
                self._finish(coro._value())
        elif waits_for is None:
            self._loop._ready.append(self)
        else:
            self._wait_for(waits_for)

    def _wait_for(self, other: _Wait) -> None:
        if other is self:
            text = "Task cannot await on itself"
            RefuseLater(False, "a task that waits for itself is not supported yet")
            raise RuntimeError(text)
        other._add_waiter(self)
        self._waits_for = other
        if self._must_cancel and other._cancel(self._message):
            self._must_cancel = False

    def _leave(self) -> None:
        self._loop._tasks.pop(self._number, None)

def create_task[T](coro: Coroutine[Any, Any, T], *, name: str | None = None) -> Task[T]:
    return get_running_loop().create_task(coro, name=name)

def current_task() -> _AnyTask | None:
    return get_running_loop()._task

def all_tasks() -> set[_AnyTask]:
    return set(get_running_loop()._tasks.values())

def ensure_future[T](coro_or_future: Awaitable[T], *, loop: AbstractEventLoop | None = None) -> Future[T]:
    if isinstance(coro_or_future, Future):
        return coro_or_future
    coro = coro_or_future if isinstance(coro_or_future, Coroutine) else _wrap_awaitable(coro_or_future)
    return (loop if loop is not None else get_event_loop()).create_task(coro)

async def _wrap_awaitable[T](awaitable: Awaitable[T]) -> T:
    return await awaitable

# ---- Sleeping ----

# Lets all others go first.
@final
class _Pass(Awaitable[None]):
    def _must_wait(self) -> bool:
        return True

    def _add_waiter(self, waiter: _Wait) -> None:
        get_running_loop()._ready.append(waiter)

    def _value(self) -> None:
        return None

_pass = _Pass()

async def sleep(delay: float) -> None:
    if delay <= 0:
        await _pass
        return
    if math.isnan(delay):
        raise ValueError("Invalid delay: NaN (not a number)")
    loop = get_running_loop()
    future: Future[None] = loop.create_future()
    timer = loop.call_later(delay, lambda: _release(future))
    try:
        await future
    finally:
        timer.cancel()

async def sleep[T](delay: float, result: T) -> T:
    await sleep(delay)
    return result

def _release(future: Future[None]) -> None:
    if not future.done():
        future._finish(None)

# ---- Several at once ----

# Tells a future when one of those that it is made of is done.
@final
class _Child(_Wait):
    def __init__(self, future: _Wait, outer: "_Group") -> None:
        self._future = future
        self._outer = outer

    def _run(self) -> None:
        self._outer._child_done(self._future)

class _Group(Protocol):
    def _child_done(self, child: _Wait) -> None: ...

@final
class _Gathering[R](Future[R]):
    __module__ = "asyncio.tasks"

    def __init__(self, children: list[_Wait], results: Callable[[], R], keeps_errors: bool) -> None:
        super().__init__()
        self._children = children
        self._results = results
        self._keeps_errors = keeps_errors
        self._is_asked = False
        self._open = 0
        done: list[_Wait] = []
        seen: set[_Wait] = set()
        for child in children:
            if child in seen:
                continue
            seen.add(child)
            self._open += 1
            if child._must_wait():
                child._add_waiter(_Child(child, self))
            else:
                done.append(child)
        for child in done:
            self._child_done(child)
        if len(children) == 0:
            self._finish(results())

    def cancel(self, msg: str | None = None) -> bool:
        if self._stage != _PENDING:
            return False
        for child in self._children:
            if child._cancel(msg):
                self._is_asked = True
        return self._is_asked

    def _child_done(self, child: _Wait) -> None:
        self._open -= 1
        if self._stage != _PENDING or self._keeps_errors:
            # From here on, somebody knows about its exception.
            if not child._was_cancelled():
                child._problem()
        else:
            error = child._problem()
            if error is not None:
                self._fail(error)
        if self._stage != _PENDING:
            return
        if self._open == 0:
            if self._is_asked:
                self._fail(CancelledError())
            else:
                self._finish(self._results())

def _all_futures[T](them: Iterable[Awaitable[T]]) -> list[Future[T]]:
    known: dict[Awaitable[T], Future[T]] = {}
    futures: list[Future[T]] = []
    for one in them:
        if one not in known:
            known[one] = ensure_future(one)
        futures.append(known[one])
    return futures

def gather[T](*coros_or_futures: Awaitable[T], return_exceptions: Literal[False] = False) -> Future[list[T]]:
    futures = _all_futures(coros_or_futures)
    return _Gathering([future for future in futures], lambda: [future._answer for future in futures], False)

def gather[T](*coros_or_futures: Awaitable[T], return_exceptions: bool) -> Future[list[T | BaseException]]:
    futures = _all_futures(coros_or_futures)
    return _Gathering([future for future in futures], lambda: [future._outcome() for future in futures], True)

def gather[A, B](
        a: Awaitable[A], b: Awaitable[B], /, *, return_exceptions: Literal[False] = False) -> Future[list[A | B]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    return _Gathering([aa, bb], lambda: [aa._answer, bb._answer], False)

def gather[A, B](
        a: Awaitable[A], b: Awaitable[B], /, *, return_exceptions: bool) -> Future[list[A | B | BaseException]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    return _Gathering([aa, bb], lambda: [aa._outcome(), bb._outcome()], True)

def gather[A, B, C](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], /, *, return_exceptions: Literal[False] = False) -> Future[list[A | B | C]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    return _Gathering([aa, bb, cc], lambda: [aa._answer, bb._answer, cc._answer], False)

def gather[A, B, C](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], /, *, return_exceptions: bool) -> Future[list[A | B | C | BaseException]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    return _Gathering([aa, bb, cc], lambda: [aa._outcome(), bb._outcome(), cc._outcome()], True)

def gather[A, B, C, D](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], /, *, return_exceptions: Literal[False] = False) -> Future[list[A | B | C | D]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    return _Gathering([aa, bb, cc, dd], lambda: [aa._answer, bb._answer, cc._answer, dd._answer], False)

def gather[A, B, C, D](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], /, *, return_exceptions: bool) -> Future[list[A | B | C | D | BaseException]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    return _Gathering([aa, bb, cc, dd], lambda: [aa._outcome(), bb._outcome(), cc._outcome(), dd._outcome()], True)

def gather[A, B, C, D, E](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], e: Awaitable[E], /, *, return_exceptions: Literal[False] = False) -> Future[list[A | B | C | D | E]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    ee = ensure_future(e)
    return _Gathering([aa, bb, cc, dd, ee], lambda: [aa._answer, bb._answer, cc._answer, dd._answer, ee._answer], False)

def gather[A, B, C, D, E](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], e: Awaitable[E], /, *, return_exceptions: bool) -> Future[list[A | B | C | D | E | BaseException]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    ee = ensure_future(e)
    return _Gathering([aa, bb, cc, dd, ee], lambda: [aa._outcome(), bb._outcome(), cc._outcome(), dd._outcome(), ee._outcome()], True)

def gather[A, B, C, D, E, F](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], e: Awaitable[E], f: Awaitable[F], /, *, return_exceptions: Literal[False] = False) -> Future[list[A | B | C | D | E | F]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    ee = ensure_future(e)
    ff = ensure_future(f)
    return _Gathering([aa, bb, cc, dd, ee, ff], lambda: [aa._answer, bb._answer, cc._answer, dd._answer, ee._answer, ff._answer], False)

def gather[A, B, C, D, E, F](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], e: Awaitable[E], f: Awaitable[F], /, *, return_exceptions: bool) -> Future[list[A | B | C | D | E | F | BaseException]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    ee = ensure_future(e)
    ff = ensure_future(f)
    return _Gathering([aa, bb, cc, dd, ee, ff], lambda: [aa._outcome(), bb._outcome(), cc._outcome(), dd._outcome(), ee._outcome(), ff._outcome()], True)

# The same for `a, b = await gather(...)`, where each result can keep its own type.
def _gather_apart[A, B](
        a: Awaitable[A], b: Awaitable[B], /, *, return_exceptions: Literal[False] = False) -> Future[tuple[A, B]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    return _Gathering([aa, bb], lambda: (aa._answer, bb._answer), False)

def _gather_apart[A, B](
        a: Awaitable[A], b: Awaitable[B], /, *, return_exceptions: bool) -> Future[tuple[A | BaseException, B | BaseException]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    return _Gathering([aa, bb], lambda: (aa._outcome(), bb._outcome()), True)

def _gather_apart[A, B, C](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], /, *, return_exceptions: Literal[False] = False) -> Future[tuple[A, B, C]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    return _Gathering([aa, bb, cc], lambda: (aa._answer, bb._answer, cc._answer), False)

def _gather_apart[A, B, C](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], /, *, return_exceptions: bool) -> Future[tuple[A | BaseException, B | BaseException, C | BaseException]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    return _Gathering([aa, bb, cc], lambda: (aa._outcome(), bb._outcome(), cc._outcome()), True)

def _gather_apart[A, B, C, D](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], /, *, return_exceptions: Literal[False] = False) -> Future[tuple[A, B, C, D]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    return _Gathering([aa, bb, cc, dd], lambda: (aa._answer, bb._answer, cc._answer, dd._answer), False)

def _gather_apart[A, B, C, D](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], /, *, return_exceptions: bool) -> Future[tuple[A | BaseException, B | BaseException, C | BaseException, D | BaseException]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    return _Gathering([aa, bb, cc, dd], lambda: (aa._outcome(), bb._outcome(), cc._outcome(), dd._outcome()), True)

def _gather_apart[A, B, C, D, E](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], e: Awaitable[E], /, *, return_exceptions: Literal[False] = False) -> Future[tuple[A, B, C, D, E]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    ee = ensure_future(e)
    return _Gathering([aa, bb, cc, dd, ee], lambda: (aa._answer, bb._answer, cc._answer, dd._answer, ee._answer), False)

def _gather_apart[A, B, C, D, E](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], e: Awaitable[E], /, *, return_exceptions: bool) -> Future[tuple[A | BaseException, B | BaseException, C | BaseException, D | BaseException, E | BaseException]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    ee = ensure_future(e)
    return _Gathering([aa, bb, cc, dd, ee], lambda: (aa._outcome(), bb._outcome(), cc._outcome(), dd._outcome(), ee._outcome()), True)

def _gather_apart[A, B, C, D, E, F](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], e: Awaitable[E], f: Awaitable[F], /, *, return_exceptions: Literal[False] = False) -> Future[tuple[A, B, C, D, E, F]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    ee = ensure_future(e)
    ff = ensure_future(f)
    return _Gathering([aa, bb, cc, dd, ee, ff], lambda: (aa._answer, bb._answer, cc._answer, dd._answer, ee._answer, ff._answer), False)

def _gather_apart[A, B, C, D, E, F](
        a: Awaitable[A], b: Awaitable[B], c: Awaitable[C], d: Awaitable[D], e: Awaitable[E], f: Awaitable[F], /, *, return_exceptions: bool) -> Future[tuple[A | BaseException, B | BaseException, C | BaseException, D | BaseException, E | BaseException, F | BaseException]]:
    aa = ensure_future(a)
    bb = ensure_future(b)
    cc = ensure_future(c)
    dd = ensure_future(d)
    ee = ensure_future(e)
    ff = ensure_future(f)
    return _Gathering([aa, bb, cc, dd, ee, ff], lambda: (aa._outcome(), bb._outcome(), cc._outcome(), dd._outcome(), ee._outcome(), ff._outcome()), True)

FIRST_COMPLETED = "FIRST_COMPLETED"
FIRST_EXCEPTION = "FIRST_EXCEPTION"
ALL_COMPLETED = "ALL_COMPLETED"

@final
class _Watch(_Wait):
    def __init__(self, count: int, until: str) -> None:
        self.count = count
        self.until = until
        self.future: Future[None] = Future()
        self.timer: TimerHandle | None = None

    def _child_done(self, child: _Wait) -> None:
        self.count -= 1
        if self.count <= 0 or self.until == FIRST_COMPLETED or (
                self.until == FIRST_EXCEPTION and not child._was_cancelled() and child._problem() is not None):
            if self.timer is not None:
                self.timer.cancel()
            _release(self.future)

async def wait[F: _Wait](
        fs: Iterable[F], *, timeout: float | None = None, return_when: str = ALL_COMPLETED) -> tuple[set[F], set[F]]:
    futures = list(set(fs))
    if len(futures) == 0:
        raise ValueError("Set of Tasks/Futures is empty.")
    if return_when not in (FIRST_COMPLETED, FIRST_EXCEPTION, ALL_COMPLETED):
        raise ValueError(f"Invalid return_when value: {return_when}")
    watch = _Watch(len(futures), return_when)
    if timeout is not None:
        watch.timer = get_running_loop().call_later(timeout, lambda: _release(watch.future))
    waiters = [_Child(future, watch) for future in futures]
    for index in range(len(futures)):
        futures[index]._add_waiter(waiters[index])
    try:
        await watch.future
    finally:
        if watch.timer is not None:
            watch.timer.cancel()
        for index in range(len(futures)):
            futures[index]._drop_waiter(waiters[index])
    done = {future for future in futures if not future._must_wait()}
    return done, {future for future in futures if future._must_wait()}

# Runs a function once a future is done.
@final
class _Then(_Wait):
    def __init__(self, action: Callable[[], None]) -> None:
        self._action = action

    def _run(self) -> None:
        self._action()

async def _cancel_and_wait[T](future: Future[T]) -> None:
    waiter: Future[None] = Future()
    then = _Then(lambda: _release(waiter))
    future._add_waiter(then)
    try:
        future.cancel()
        await waiter
    finally:
        future._drop_waiter(then)

async def wait_for[T](fut: Awaitable[T], timeout: float | None) -> T:
    if timeout is not None and timeout <= 0:
        future = ensure_future(fut)
        if future.done():
            return future.result()
        await _cancel_and_wait(future)
        try:
            return future.result()
        except CancelledError as error:
            raise TimeoutError from error
    async with _timeout(timeout):
        return await fut

# Gives them in the order in which they are done, as something to wait for.
@final
class _AsCompleted[T]:
    __module__ = "asyncio.tasks"

    def __init__(self, futures: list[Future[T]], timeout: float | None) -> None:
        self._done: Queue[Future[T] | None] = Queue()
        self._left = len(futures)
        self._open: dict[Future[T], bool] = {future: True for future in futures}
        self._timer: TimerHandle | None = None
        for future in futures:
            self._watch(future)
        if timeout is not None and len(futures) > 0:
            self._timer = get_event_loop().call_later(timeout, self._run_out)

    def __iter__(self) -> "_AsCompleted[T]":
        return self

    def __next__(self) -> Coroutine[Any, Any, T]:
        if self._left == 0:
            raise StopIteration
        self._left -= 1
        return self._next_one()

    def _watch(self, future: Future[T]) -> None:
        future._add_waiter(_Then(lambda: self._child_done(future)))

    def _run_out(self) -> None:
        for _ in range(len(self._open)):
            self._done.put_nowait(None)
        self._open.clear()

    def _child_done(self, future: Future[T]) -> None:
        if future not in self._open:
            return
        del self._open[future]
        self._done.put_nowait(future)
        if len(self._open) == 0 and self._timer is not None:
            self._timer.cancel()

    async def _next_one(self) -> T:
        try:
            future = await self._done.get()
        except BaseException:
            self._left += 1
            raise
        if future is None:
            raise TimeoutError
        return future.result()

def as_completed[T](fs: Iterable[Awaitable[T]], *, timeout: float | None = None) -> _AsCompleted[T]:
    futures = [ensure_future(one) for one in fs]
    return _AsCompleted(futures, timeout)

def shield[T](arg: Awaitable[T]) -> Future[T]:
    inner = ensure_future(arg)
    if inner.done():
        return inner
    outer: Future[T] = Future(loop=inner.get_loop())
    then = _Then(lambda: _pass_on(inner, outer))
    inner._add_waiter(then)
    outer._add_waiter(_Then(lambda: inner._drop_waiter(then)))
    return outer

def _pass_on[T](inner: Future[T], outer: Future[T]) -> None:
    if outer.cancelled():
        return
    if inner.cancelled():
        outer.cancel()
        return
    error = inner.exception()
    if error is not None:
        outer._fail(error)
    else:
        outer._finish(inner._answer)

# ---- Time limits ----

_CREATED = "created"
_ENTERED = "active"
_EXPIRING = "expiring"
_EXPIRED = "expired"
_EXITED = "finished"

@final
class Timeout:
    __module__ = "asyncio.timeouts"

    def __init__(self, when: float | None) -> None:
        self._stage = _CREATED
        self._timer: Handle | None = None
        self._task: _AnyTask | None = None
        self._requests = 0
        self._when = when

    def when(self) -> float | None:
        return self._when

    def expired(self) -> bool:
        return self._stage in (_EXPIRING, _EXPIRED)

    def reschedule(self, when: float | None) -> None:
        if self._stage == _CREATED:
            raise RuntimeError("Timeout has not been entered")
        if self._stage != _ENTERED:
            raise RuntimeError(f"Cannot change state of {self._stage} Timeout")
        self._when = when
        if self._timer is not None:
            self._timer.cancel()
            self._timer = None
        if when is not None:
            loop = get_running_loop()
            if when <= loop.time():
                self._timer = loop.call_soon(self._on_timeout)
            else:
                self._timer = loop.call_at(when, self._on_timeout)

    def __repr__(self) -> str:
        if self._stage != _ENTERED:
            return f"<Timeout [{self._stage}]>"
        when = round(self._when, 3) if self._when is not None else None
        return f"<Timeout [{self._stage}] when={when}>"

    async def __aenter__(self) -> "Timeout":
        if self._stage != _CREATED:
            raise RuntimeError("Timeout has already been entered")
        task = current_task()
        if task is None:
            raise RuntimeError("Timeout should be used inside a task")
        self._stage = _ENTERED
        self._task = task
        self._requests = task.cancelling()
        self.reschedule(self._when)
        return self

    async def __aexit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        if self._timer is not None:
            self._timer.cancel()
            self._timer = None
        if self._stage == _EXPIRING:
            self._stage = _EXPIRED
            task = self._task
            if task is not None and task.uncancel() <= self._requests and isinstance(error, CancelledError):
                raise TimeoutError from error
        elif self._stage == _ENTERED:
            self._stage = _EXITED

    def _on_timeout(self) -> None:
        if self._task is not None:
            self._task.cancel()
        self._stage = _EXPIRING
        self._timer = None

def timeout(delay: float | None) -> Timeout:
    return Timeout(get_running_loop().time() + delay if delay is not None else None)

def timeout_at(when: float | None) -> Timeout:
    return Timeout(when)

# Where `timeout` is the name of a parameter.
def _timeout(delay: float | None) -> Timeout:
    return timeout(delay)

# ---- Groups of tasks ----

@final
class _Member(_Wait):
    def __init__(self, task: _Wait, group: "TaskGroup", number: int) -> None:
        self._task = task
        self._group = group
        self._number = number

    def _run(self) -> None:
        self._group._task_done(self._task, self._number)

@final
class TaskGroup:
    __module__ = "asyncio.taskgroups"

    def __init__(self) -> None:
        self._is_entered = False
        self._is_exiting = False
        self._is_aborting = False
        self._parent: _AnyTask | None = None
        self._has_cancelled_parent = False
        self._tasks: dict[int, _Wait] = {}
        self._count = 0
        self._errors: list[BaseException] = []
        self._worst: BaseException | None = None
        self._all_done: Future[None] | None = None

    def __repr__(self) -> str:
        text = "<TaskGroup"
        if len(self._tasks) > 0:
            text += f" tasks={len(self._tasks)}"
        if len(self._errors) > 0:
            text += f" errors={len(self._errors)}"
        if self._is_aborting:
            text += " cancelling"
        elif self._is_entered:
            text += " entered"
        return text + ">"

    async def __aenter__(self) -> "TaskGroup":
        if self._is_entered:
            raise RuntimeError(f"TaskGroup {self!r} has already been entered")
        self._parent = current_task()
        if self._parent is None:
            raise RuntimeError(f"TaskGroup {self!r} cannot determine the parent task")
        self._is_entered = True
        return self

    async def __aexit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self._is_exiting = True
        if self._worst is None and isinstance(error, (SystemExit, KeyboardInterrupt)):
            self._worst = error
        cancelled: BaseException | None = error if isinstance(error, CancelledError) else None
        if error is not None and not self._is_aborting:
            self._abort()
        later: BaseException | None = None
        while len(self._tasks) > 0:
            all_done: Future[None] = Future()
            self._all_done = all_done
            try:
                await all_done
            except CancelledError as problem:
                later = problem
                if not self._is_aborting:
                    cancelled = problem
                    self._abort()
            self._all_done = None
        if self._worst is not None:
            raise self._worst
        parent = self._parent
        if self._has_cancelled_parent and parent is not None:
            if parent.uncancel() == 0:
                cancelled = None
            elif cancelled is None:
                cancelled = later
        if cancelled is not None and len(self._errors) == 0:
            raise cancelled
        if error is not None and not isinstance(error, CancelledError):
            self._errors.append(error)
        if len(self._errors) == 0:
            return
        if parent is not None and parent.cancelling() > 0:
            # The number of those who want to cancel it stays the same.
            parent.uncancel()
            parent.cancel()
        if isinstance(error, GeneratorExit) and len(self._errors) == 1:
            raise error
        raise BaseExceptionGroup("unhandled errors in a TaskGroup", self._errors) from None

    def create_task[T](self, coro: Coroutine[Any, Any, T], *, name: str | None = None) -> Task[T]:
        if not self._is_entered:
            coro.close()
            raise RuntimeError(f"TaskGroup {self!r} has not been entered")
        if self._is_exiting and len(self._tasks) == 0:
            coro.close()
            raise RuntimeError(f"TaskGroup {self!r} is finished")
        if self._is_aborting:
            coro.close()
            raise RuntimeError(f"TaskGroup {self!r} is shutting down")
        task = create_task(coro, name=name)
        self._count += 1
        self._tasks[self._count] = task
        task._add_waiter(_Member(task, self, self._count))
        return task

    def _abort(self) -> None:
        self._is_aborting = True
        for task in list(self._tasks.values()):
            if task._must_wait():
                task._cancel(None)

    def _task_done(self, task: _Wait, number: int) -> None:
        self._tasks.pop(number, None)
        if self._all_done is not None and len(self._tasks) == 0:
            _release(self._all_done)
        if task._was_cancelled():
            return
        error = task._problem()
        if error is None:
            return
        self._errors.append(error)
        if self._worst is None and isinstance(error, (SystemExit, KeyboardInterrupt)):
            self._worst = error
        parent = self._parent
        if parent is not None and not self._is_aborting and not self._has_cancelled_parent:
            self._abort()
            self._has_cancelled_parent = True
            parent.cancel()

# ---- Waiting for each other ----

# What tasks wait for belongs to the event loop of the first one that has to wait.
class _Shared:
    def __init__(self) -> None:
        self._home: AbstractEventLoop | None = None

    def _new_waiter(self) -> Future[None]:
        loop = get_running_loop()
        if self._home is None:
            self._home = loop
        RefuseLater(self._home is loop, "using a lock, event or queue in a second event loop is not supported yet")
        return loop.create_future()

@final
class Lock(_Shared):
    __module__ = "asyncio.locks"

    def __init__(self) -> None:
        super().__init__()
        self._waiters: deque[Future[None]] = deque()
        self._is_locked = False

    async def __aenter__(self) -> None:
        await self.acquire()

    async def __aexit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.release()

    def locked(self) -> bool:
        return self._is_locked

    async def acquire(self) -> Literal[True]:
        if not self._is_locked and all(waiter.cancelled() for waiter in self._waiters):
            self._is_locked = True
            return True
        waiter = self._new_waiter()
        self._waiters.append(waiter)
        try:
            try:
                await waiter
            finally:
                self._waiters.remove(waiter)
        except CancelledError:
            if not self._is_locked:
                self._wake()
            raise
        self._is_locked = True
        return True

    def release(self) -> None:
        if not self._is_locked:
            raise RuntimeError("Lock is not acquired.")
        self._is_locked = False
        self._wake()

    def _wake(self) -> None:
        if len(self._waiters) > 0:
            _release(self._waiters[0])

@final
class Event(_Shared):
    __module__ = "asyncio.locks"

    def __init__(self) -> None:
        super().__init__()
        self._waiters: deque[Future[None]] = deque()
        self._is_set = False

    def is_set(self) -> bool:
        return self._is_set

    def set(self) -> None:
        if not self._is_set:
            self._is_set = True
            for waiter in self._waiters:
                _release(waiter)

    def clear(self) -> None:
        self._is_set = False

    async def wait(self) -> Literal[True]:
        if self._is_set:
            return True
        waiter = self._new_waiter()
        self._waiters.append(waiter)
        try:
            await waiter
            return True
        finally:
            self._waiters.remove(waiter)

@final
class Condition(_Shared):
    __module__ = "asyncio.locks"

    def __init__(self, lock: Lock | None = None) -> None:
        super().__init__()
        self._lock = lock if lock is not None else Lock()
        self._waiters: deque[Future[None]] = deque()

    async def __aenter__(self) -> None:
        await self._lock.acquire()

    async def __aexit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self._lock.release()

    def locked(self) -> bool:
        return self._lock.locked()

    async def acquire(self) -> Literal[True]:
        return await self._lock.acquire()

    def release(self) -> None:
        self._lock.release()

    async def wait(self) -> Literal[True]:
        if not self._lock.locked():
            raise RuntimeError("cannot wait on un-acquired lock")
        waiter = self._new_waiter()
        self._lock.release()
        try:
            try:
                self._waiters.append(waiter)
                try:
                    await waiter
                    return True
                finally:
                    self._waiters.remove(waiter)
            finally:
                await self._acquire_again()
        except BaseException:
            self._notify(1)
            raise

    # Whoever cancels the task has to wait until it has the lock again.
    async def _acquire_again(self) -> None:
        cancelled: CancelledError | None = None
        while True:
            try:
                await self._lock.acquire()
                break
            except CancelledError as error:
                cancelled = error
        if cancelled is not None:
            raise cancelled

    async def wait_for[T](self, predicate: Callable[[], T]) -> T:
        result = predicate()
        while not result:
            await self.wait()
            result = predicate()
        return result

    def notify(self, n: int = 1) -> None:
        if not self._lock.locked():
            raise RuntimeError("cannot notify on un-acquired lock")
        self._notify(n)

    def notify_all(self) -> None:
        self.notify(len(self._waiters))

    def _notify(self, count: int) -> None:
        for waiter in self._waiters:
            if count <= 0:
                break
            if not waiter.done():
                count -= 1
                _release(waiter)

class Semaphore(_Shared):
    __module__ = "asyncio.locks"

    def __init__(self, value: int = 1) -> None:
        if value < 0:
            raise ValueError("Semaphore initial value must be >= 0")
        super().__init__()
        self._waiters: deque[Future[None]] = deque()
        self._value = value

    async def __aenter__(self) -> None:
        await self.acquire()

    async def __aexit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.release()

    def locked(self) -> bool:
        return self._value == 0 or any(not waiter.cancelled() for waiter in self._waiters)

    async def acquire(self) -> Literal[True]:
        if not self.locked():
            self._value -= 1
            return True
        waiter = self._new_waiter()
        self._waiters.append(waiter)
        try:
            try:
                await waiter
            finally:
                self._waiters.remove(waiter)
        except CancelledError:
            if waiter.done() and not waiter.cancelled():
                self._value += 1
            raise
        finally:
            while self._value > 0 and self._wake():
                pass
        return True

    def release(self) -> None:
        self._value += 1
        self._wake()

    def _wake(self) -> bool:
        for waiter in self._waiters:
            if not waiter.done():
                self._value -= 1
                _release(waiter)
                return True
        return False

@final
class BoundedSemaphore(Semaphore):
    __module__ = "asyncio.locks"

    def __init__(self, value: int = 1) -> None:
        super().__init__(value)
        self._most = value

    def release(self) -> None:
        if self._value >= self._most:
            raise ValueError("BoundedSemaphore released too many times")
        super().release()

# ---- Queues ----

class QueueEmpty(Exception):
    __module__ = "asyncio.queues"

class QueueFull(Exception):
    __module__ = "asyncio.queues"

class QueueShutDown(Exception):
    __module__ = "asyncio.queues"

class Queue[T](_Shared):
    __module__ = "asyncio.queues"

    def __init__(self, maxsize: int = 0) -> None:
        super().__init__()
        self._maxsize = maxsize
        self._getters: deque[Future[None]] = deque()
        self._putters: deque[Future[None]] = deque()
        self._items: deque[T] = deque()
        self._unfinished = 0
        self._finished = Event()
        self._finished.set()
        self._is_shut = False

    def _get(self) -> T:
        return self._items.popleft()

    def _put(self, item: T) -> None:
        self._items.append(item)

    def __str__(self) -> str:
        text = f"<{type(self).__name__} maxsize={self._maxsize}"
        RefuseLater(self.empty(), "the text of an `asyncio.Queue` with something in it is not supported yet")
        if len(self._getters) > 0:
            text += f" _getters[{len(self._getters)}]"
        if len(self._putters) > 0:
            text += f" _putters[{len(self._putters)}]"
        if self._unfinished > 0:
            text += f" tasks={self._unfinished}"
        return text + (" shutdown>" if self._is_shut else ">")

    @property
    def maxsize(self) -> int:
        return self._maxsize

    def qsize(self) -> int:
        return len(self._items)

    def empty(self) -> bool:
        return self.qsize() == 0

    def full(self) -> bool:
        return 0 < self._maxsize <= self.qsize()

    async def put(self, item: T) -> None:
        while self.full():
            if self._is_shut:
                raise QueueShutDown
            putter = self._new_waiter()
            self._putters.append(putter)
            try:
                await putter
            except BaseException:
                putter.cancel()
                _forget(self._putters, putter)
                if not self.full() and not putter.cancelled():
                    _wake_next(self._putters)
                raise
        if self._is_shut:
            raise QueueShutDown
        self._add(item)

    def put_nowait(self, item: T) -> None:
        if self._is_shut:
            raise QueueShutDown
        if self.full():
            raise QueueFull
        self._add(item)

    def _add(self, item: T) -> None:
        self._put(item)
        self._unfinished += 1
        self._finished.clear()
        _wake_next(self._getters)

    async def get(self) -> T:
        while self.empty():
            if self._is_shut:
                raise QueueShutDown
            getter = self._new_waiter()
            self._getters.append(getter)
            try:
                await getter
            except BaseException:
                getter.cancel()
                _forget(self._getters, getter)
                if not self.empty() and not getter.cancelled():
                    _wake_next(self._getters)
                raise
        return self._take()

    def get_nowait(self) -> T:
        if self.empty():
            if self._is_shut:
                raise QueueShutDown
            raise QueueEmpty
        return self._take()

    def _take(self) -> T:
        item = self._get()
        _wake_next(self._putters)
        return item

    def task_done(self) -> None:
        if self._unfinished <= 0:
            raise ValueError("task_done() called too many times")
        self._unfinished -= 1
        if self._unfinished == 0:
            self._finished.set()

    async def join(self) -> None:
        if self._unfinished > 0:
            await self._finished.wait()

    def shutdown(self, immediate: bool = False) -> None:
        self._is_shut = True
        if immediate:
            while not self.empty():
                self._get()
                if self._unfinished > 0:
                    self._unfinished -= 1
            if self._unfinished == 0:
                self._finished.set()
        while len(self._getters) > 0:
            _release(self._getters.popleft())
        while len(self._putters) > 0:
            _release(self._putters.popleft())

@final
class LifoQueue[T](Queue[T]):
    __module__ = "asyncio.queues"

    def _get(self) -> T:
        return self._items.pop()

@final
class PriorityQueue[T](Queue[T]):
    __module__ = "asyncio.queues"

    def __init__(self, maxsize: int = 0) -> None:
        super().__init__(maxsize)
        self._heap: list[T] = []

    def _get(self) -> T:
        return heappop(self._heap)

    def _put(self, item: T) -> None:
        heappush(self._heap, item)

    def qsize(self) -> int:
        return len(self._heap)

def _forget(waiters: deque[Future[None]], waiter: Future[None]) -> None:
    if waiter in waiters:
        waiters.remove(waiter)

def _wake_next(waiters: deque[Future[None]]) -> None:
    while len(waiters) > 0:
        waiter = waiters.popleft()
        if not waiter.done():
            _release(waiter)
            break

# Lets tasks go on once a number of them is there.
@final
class Barrier:
    __module__ = "asyncio.locks"

    def __init__(self, parties: int) -> None:
        if parties < 1:
            raise ValueError("parties must be >= 1")
        self._changed = Condition()
        self._parties = parties
        self._stage = "filling"
        self._count = 0

    async def __aenter__(self) -> int:
        return await self.wait()

    async def __aexit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        pass

    @property
    def parties(self) -> int:
        return self._parties

    @property
    def n_waiting(self) -> int:
        return self._count if self._stage == "filling" else 0

    @property
    def broken(self) -> bool:
        return self._stage == "broken"

    async def wait(self) -> int:
        async with self._changed:
            await self._changed.wait_for(lambda: self._stage not in ("draining", "resetting"))
            if self._stage == "broken":
                raise BrokenBarrierError("Barrier aborted")
            index = self._count
            self._count += 1
            try:
                if index + 1 == self._parties:
                    self._stage = "draining"
                    self._changed.notify_all()
                else:
                    await self._changed.wait_for(lambda: self._stage != "filling")
                    if self._stage in ("broken", "resetting"):
                        raise BrokenBarrierError("Abort or reset of barrier")
                return index
            finally:
                self._count -= 1
                if self._count == 0:
                    if self._stage in ("resetting", "draining"):
                        self._stage = "filling"
                    self._changed.notify_all()

    async def reset(self) -> None:
        async with self._changed:
            self._stage = "resetting" if self._count > 0 else "filling"
            self._changed.notify_all()

    async def abort(self) -> None:
        async with self._changed:
            self._stage = "broken"
            self._changed.notify_all()

# ---- Running ----

@final
class Runner:
    __module__ = "asyncio.runners"

    def __init__(self, *, debug: bool | None = None,
                 loop_factory: Callable[[], AbstractEventLoop] | None = None) -> None:
        self._debug = debug
        self._loop_factory = loop_factory
        self._loop: AbstractEventLoop | None = None
        self._is_closed = False

    def __enter__(self) -> "Runner":
        self.get_loop()
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        self.close()

    def get_loop(self) -> AbstractEventLoop:
        if self._is_closed:
            raise RuntimeError("Runner is closed")
        if self._loop is None:
            if self._loop_factory is None:
                self._loop = new_event_loop()
                set_event_loop(self._loop)
            else:
                self._loop = self._loop_factory()
            if self._debug is not None:
                self._loop.set_debug(self._debug)
        return self._loop

    def run[T](self, coro: Awaitable[T]) -> T:
        if _running is not None:
            raise RuntimeError("Runner.run() cannot be called from a running event loop")
        loop = self.get_loop()
        return loop.run_until_complete(ensure_future(coro, loop=loop))

    def close(self) -> None:
        loop = self._loop
        if loop is None or self._is_closed:
            return
        try:
            _cancel_all(loop)
            loop.run_until_complete(loop.shutdown_asyncgens())
            loop.run_until_complete(loop.shutdown_default_executor())
        finally:
            if self._loop_factory is None:
                set_event_loop(None)
            loop.close()
            self._loop = None
            self._is_closed = True

# Comes to its end once this many tasks have.
@final
class _Countdown(_Wait):
    def __init__(self, count: int, loop: AbstractEventLoop) -> None:
        self._count = count
        self.over: Future[None] = Future(loop=loop)

    def _run(self) -> None:
        self._count -= 1
        if self._count == 0:
            _release(self.over)

def _cancel_all(loop: AbstractEventLoop) -> None:
    tasks = list(loop._tasks.values())
    if len(tasks) == 0:
        return
    countdown = _Countdown(len(tasks), loop)
    for task in tasks:
        task.cancel()
        task._add_waiter(countdown)
    loop.run_until_complete(countdown.over)
    for task in tasks:
        if not task.cancelled():
            error = task.exception()
            if error is not None:
                _report("unhandled exception during asyncio.run() shutdown", error)

def run[T](main: Awaitable[T], *, debug: bool | None = None,
           loop_factory: Callable[[], AbstractEventLoop] | None = None) -> T:
    if _running is not None:
        raise RuntimeError("asyncio.run() cannot be called from a running event loop")
    with Runner(debug=debug, loop_factory=loop_factory) as runner:
        return runner.run(main)
