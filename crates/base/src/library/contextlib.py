from typing import AsyncContextManager, AsyncGenerator, Callable, Coroutine, Iterator, Never, Protocol, StrPath
from contextlib import contextmanager
from functools import wraps
from io import TextIOBase
from os import chdir as _go_to, getcwd
from sys import _replace_stderr, _replace_stdout, _restore_stderr, _restore_stdout

def RefuseLater(allowed: bool, text: str) -> None: ...
def AsideStarts(number: int) -> None: ...
def AsideTaken(number: int) -> str: ...
def AsideEnds(number: int) -> None: ...

class AbstractContextManager[T, E = bool | None](Protocol):
    def __enter__(self) -> T: ...
    def __exit__(self, exc_type: type[BaseException] | None, exc: BaseException | None, traceback: object) -> E: ...

class _Closes(Protocol):
    def close(self) -> None: ...

@contextmanager
def closing[T: _Closes](thing: T) -> Iterator[T]:
    try:
        yield thing
    finally:
        thing.close()

@contextmanager
def nullcontext() -> Iterator[None]:
    yield

@contextmanager
def nullcontext[T](enter_result: T) -> Iterator[T]:
    yield enter_result

# What a call of a function with `@asynccontextmanager` gives.
def ErrorPlaces(error: BaseException) -> int: ...
def ErrorForgets(error: BaseException, left: int) -> None: ...

class _AsyncManager[Y](AsyncContextManager[Y]):
    def __init__(self, generator: AsyncGenerator[Y, None]) -> None:
        self._generator = generator

    async def __aenter__(self) -> Y:
        async for value in self._generator:
            return value
        raise RuntimeError("generator didn't yield")

    async def __aexit__(self, exc_type: type[BaseException] | None, exc: BaseException | None,
                        traceback: object) -> bool | None:
        if exc is None:
            async for _ in self._generator:
                await self._stop("generator didn't stop")
            return False
        # Where the generator was isn't part of how the block failed.
        places = ErrorPlaces(exc)
        try:
            await self._generator.athrow(exc)
        except StopAsyncIteration as error:
            return error is not exc
        except BaseException as error:
            if error is not exc:
                raise
            ErrorForgets(exc, places)
            return False
        await self._stop("generator didn't stop after athrow()")
        return False

    async def _stop(self, problem: str) -> None:
        try:
            raise RuntimeError(problem)
        finally:
            await self._generator.aclose()

class _ClosesLater(Protocol):
    async def aclose(self) -> None: ...

class aclosing[T: _ClosesLater](AsyncContextManager[T]):
    def __init__(self, thing: T) -> None:
        self.thing = thing

    async def __aenter__(self) -> T:
        return self.thing

    async def __aexit__(self, exc_type: type[BaseException] | None, exc: BaseException | None,
                        traceback: object) -> bool | None:
        await self.thing.aclose()
        return None

# What `ContextDecorator` gives to a class, for a function that something waits for, and for all
# others.
def _decorate[**P, R](self, func: Callable[P, Coroutine[R]]) -> Callable[P, Coroutine[R]]:
    @wraps(func)
    async def inner(*args: P.args, **kwds: P.kwargs) -> R:
        with self:
            return await func(*args, **kwds)
        _no_result()
    return inner

def _decorate[**P, R](self, func: Callable[P, R]) -> Callable[P, R]:
    @wraps(func)
    def inner(*args: P.args, **kwds: P.kwargs) -> R:
        with self:
            return func(*args, **kwds)
        _no_result()
    return inner

# What `AsyncContextDecorator` gives to a class.
def _decorate_later[**P, R](self, func: Callable[P, Coroutine[R]]) -> Callable[P, Coroutine[R]]:
    @wraps(func)
    async def inner(*args: P.args, **kwds: P.kwargs) -> R:
        async with self:
            return await func(*args, **kwds)
        _no_result()
    return inner

def _decorate_later[**P, R](self, func: Callable[P, R]) -> Callable[P, Coroutine[R]]:
    @wraps(func)
    async def inner(*args: P.args, **kwds: P.kwargs) -> R:
        async with self:
            return func(*args, **kwds)
        _no_result()
    return inner

def _no_result() -> Never:
    RefuseLater(False, "going on without the result of a function because `__exit__` ended its exception is not supported yet")
    raise RuntimeError

class _Exits(Protocol):
    def __exit__(self, exc_type: type[BaseException] | None, exc: BaseException | None, traceback: object) -> bool | None: ...

class ExitStack:
    def __init__(self) -> None:
        self._exits: list[Callable[[BaseException | None], bool | None]] = []

    def __enter__(self) -> "ExitStack":
        return self

    def __exit__(self, exc_type: type[BaseException] | None, exc: BaseException | None, traceback: object) -> bool:
        return self._leave(exc) and exc is not None

    # Whatever is left gets an exception inside of the `except` for it, as if there were several
    # `with`s. Returns whether one of them ended it.
    def _leave(self, error: BaseException | None) -> bool:
        has_ended = False
        while self._exits:
            leave = self._exits.pop()
            try:
                if leave(error):
                    has_ended = True
                    error = None
            except BaseException as next:
                RefuseLater(not has_ended, "an exception after another one that `__exit__` has ended in an `ExitStack` is not supported yet")
                if not self._leave(next):
                    raise
                return True
        return has_ended

    def pop_all(self) -> "ExitStack":
        stack = ExitStack()
        stack._exits = self._exits
        self._exits = []
        return stack

    def push[C: _Exits](self, exit: C) -> C:
        self._exits.append(lambda error: exit.__exit__(None, error, None))
        return exit

    def push[A, B, C, R](self, exit: Callable[[A, B, C], R]) -> Callable[[A, B, C], R]:
        RefuseLater(False, "a function for `push` is not supported yet; an object with a method `__exit__` works")
        return exit

    def enter_context[T](self, cm: AbstractContextManager[T]) -> T:
        value = cm.__enter__()
        self._exits.append(lambda error: cm.__exit__(None, error, None))
        return value

    def callback[**P, R](self, callback: Callable[P, R], /, *args: P.args, **kwds: P.kwargs) -> Callable[P, R]:
        def leave(error: BaseException | None) -> None:
            callback(*args, **kwds)
        self._exits.append(leave)
        return callback

    def callback[*Ts, R](self, callback: Callable[[*Ts], R], /, *args: *Ts) -> Callable[[*Ts], R]:
        def leave(error: BaseException | None) -> None:
            callback(*args)
        self._exits.append(leave)
        return callback

    def close(self) -> None:
        self.__exit__(None, None, None)

class _EntersLater[T](Protocol):
    async def __aenter__(self) -> T: ...
    async def __aexit__(self, exc_type: type[BaseException] | None, exc: BaseException | None, traceback: object) -> bool | None: ...

class _ExitsLater(Protocol):
    async def __aexit__(self, exc_type: type[BaseException] | None, exc: BaseException | None, traceback: object) -> bool | None: ...

class AsyncExitStack:
    def __init__(self) -> None:
        self._exits: list[Callable[[BaseException | None], Coroutine[bool | None]]] = []

    async def __aenter__(self) -> "AsyncExitStack":
        return self

    async def __aexit__(self, exc_type: type[BaseException] | None, exc: BaseException | None, traceback: object) -> bool:
        return await self._leave(exc) and exc is not None

    async def _leave(self, error: BaseException | None) -> bool:
        has_ended = False
        while self._exits:
            leave = self._exits.pop()
            try:
                if await leave(error):
                    has_ended = True
                    error = None
            except BaseException as next:
                RefuseLater(not has_ended, "an exception after another one that `__aexit__` has ended in an `AsyncExitStack` is not supported yet")
                if not await self._leave(next):
                    raise
                return True
        return has_ended

    def pop_all(self) -> "AsyncExitStack":
        stack = AsyncExitStack()
        stack._exits = self._exits
        self._exits = []
        return stack

    def push[C: _Exits](self, exit: C) -> C:
        async def leave(error: BaseException | None) -> bool | None:
            return exit.__exit__(None, error, None)
        self._exits.append(leave)
        return exit

    def push[A, B, C, R](self, exit: Callable[[A, B, C], R]) -> Callable[[A, B, C], R]:
        RefuseLater(False, "a function for `push` is not supported yet; an object with a method `__exit__` works")
        return exit

    def enter_context[T](self, cm: AbstractContextManager[T]) -> T:
        value = cm.__enter__()
        async def leave(error: BaseException | None) -> bool | None:
            return cm.__exit__(None, error, None)
        self._exits.append(leave)
        return value

    def callback[**P, R](self, callback: Callable[P, R], /, *args: P.args, **kwds: P.kwargs) -> Callable[P, R]:
        async def leave(error: BaseException | None) -> bool | None:
            callback(*args, **kwds)
            return None
        self._exits.append(leave)
        return callback

    def callback[*Ts, R](self, callback: Callable[[*Ts], R], /, *args: *Ts) -> Callable[[*Ts], R]:
        async def leave(error: BaseException | None) -> bool | None:
            callback(*args)
            return None
        self._exits.append(leave)
        return callback

    def push_async_exit[C: _ExitsLater](self, exit: C) -> C:
        async def leave(error: BaseException | None) -> bool | None:
            return await exit.__aexit__(None, error, None)
        self._exits.append(leave)
        return exit

    def push_async_exit[A, B, C, R](self, exit: Callable[[A, B, C], R]) -> Callable[[A, B, C], R]:
        RefuseLater(False, "a function for `push_async_exit` is not supported yet; an object with a method `__aexit__` works")
        return exit

    async def enter_async_context[T](self, cm: _EntersLater[T]) -> T:
        value = await cm.__aenter__()
        async def leave(error: BaseException | None) -> bool | None:
            return await cm.__aexit__(None, error, None)
        self._exits.append(leave)
        return value

    def push_async_callback[**P, R](self, callback: Callable[P, Coroutine[R]], /, *args: P.args, **kwds: P.kwargs) -> Callable[P, Coroutine[R]]:
        async def leave(error: BaseException | None) -> bool | None:
            await callback(*args, **kwds)
            return None
        self._exits.append(leave)
        return callback

    async def aclose(self) -> None:
        await self.__aexit__(None, None, None)

class chdir:
    def __init__(self, path: StrPath) -> None:
        self.path = path
        self._before: list[str] = []

    def __enter__(self) -> None:
        self._before.append(getcwd())
        _go_to(self.path)

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        _go_to(self._before.pop())

# Where output and errors go, from the outside in. `None` stands for nowhere.
_outputs: list[TextIOBase | None] = []
_errors: list[TextIOBase | None] = []

# The compiler calls this after everything that can print.
def _printed() -> None:
    if _outputs:
        text = AsideTaken(1)
        target = _outputs[-1]
        if text and target is not None:
            target.write(text)
    if _errors:
        text = AsideTaken(2)
        target = _errors[-1]
        if text and target is not None:
            target.write(text)

def _send_output(target: TextIOBase | None) -> None:
    _printed()
    _outputs.append(target)
    _replace_stdout()
    AsideStarts(1)

def _send_errors(target: TextIOBase | None) -> None:
    _printed()
    _errors.append(target)
    _replace_stderr()
    AsideStarts(2)

def _end_output() -> None:
    try:
        _printed()
    finally:
        _outputs.pop()
        AsideEnds(1)
        _restore_stdout()

def _end_errors() -> None:
    try:
        _printed()
    finally:
        _errors.pop()
        AsideEnds(2)
        _restore_stderr()

class _Output[T: TextIOBase]:
    def __init__(self, new_target: T) -> None:
        self._new_target = new_target

    def __enter__(self) -> T:
        _send_output(self._new_target)
        return self._new_target

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        _end_output()

class _NoOutput:
    def __enter__(self) -> None:
        _send_output(None)

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        _end_output()

# Only `None` is something else than a file here.
def redirect_stdout(new_target: bool | None) -> _NoOutput:
    return _NoOutput()

def redirect_stdout[T: TextIOBase](new_target: T) -> _Output[T]:
    return _Output(new_target)

class _Errors[T: TextIOBase]:
    def __init__(self, new_target: T) -> None:
        self._new_target = new_target

    def __enter__(self) -> T:
        _send_errors(self._new_target)
        return self._new_target

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        _end_errors()

class _NoErrors:
    def __enter__(self) -> None:
        _send_errors(None)

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: object) -> None:
        _end_errors()

# Only `None` is something else than a file here.
def redirect_stderr(new_target: bool | None) -> _NoErrors:
    return _NoErrors()

def redirect_stderr[T: TextIOBase](new_target: T) -> _Errors[T]:
    return _Errors(new_target)
