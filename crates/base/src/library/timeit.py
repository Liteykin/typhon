# Later: Timer.print_exc main reindent
# Code in a text is a function of the program that the compiler makes: `code`. It isn't there if
# nobody knows the text before the program runs. What a call leaves out has a version of its own,
# because a function there can return anything.
from time import perf_counter as default_timer
from typing import Callable, Literal

default_number = 1000000
default_repeat = 5
default_target_time = 0.2

def _nothing() -> None:
    pass

def _timeit_rounds[T](statement: Callable[[], T], timer: Callable[[], float], number: int) -> float:
    start = timer()
    for _ in range(number):
        statement()
    return timer() - start

class _TimeitRun:
    def __init__(self, timer: Callable[[], float], number: int) -> None:
        self._timer = timer
        self._number = number

    def rounds(self, statement: Callable[[], None]) -> float:
        return _timeit_rounds(statement, self._timer, self._number)

def timeit[S, T](stmt: Callable[[], S], setup: Callable[[], T], timer: Callable[[], float] = default_timer,
                 number: int = default_number, globals: Literal[None] = None) -> float:
    setup()
    return _timeit_rounds(stmt, timer, number)

def timeit(stmt: str = "pass", setup: str = "pass", timer: Callable[[], float] = default_timer,
           number: int = default_number, globals: Literal[None] = None, *,
           code: Callable[[_TimeitRun], float]) -> float:
    return code(_TimeitRun(timer, number))

def timeit[S](stmt: Callable[[], S], *, timer: Callable[[], float] = default_timer, number: int = default_number,
              globals: Literal[None] = None) -> float:
    return _timeit_rounds(stmt, timer, number)

def timeit[T](*, setup: Callable[[], T], timer: Callable[[], float] = default_timer, number: int = default_number,
              globals: Literal[None] = None) -> float:
    setup()
    return _timeit_rounds(_nothing, timer, number)

def timeit(*, timer: Callable[[], float] = default_timer, number: int = default_number,
           globals: Literal[None] = None) -> float:
    return _timeit_rounds(_nothing, timer, number)

def timeit[T](stmt: str, setup: Callable[[], T], timer: Callable[[], float] = default_timer,
              number: int = default_number, globals: Literal[None] = None, *,
              code: Callable[[_TimeitRun], float]) -> float:
    setup()
    return code(_TimeitRun(timer, number))

def timeit[S](stmt: Callable[[], S], setup: str, timer: Callable[[], float] = default_timer,
              number: int = default_number, globals: Literal[None] = None, *, code: Callable[[], None]) -> float:
    code()
    return _timeit_rounds(stmt, timer, number)

def timeit[T](stmt: str, setup: T, timer: Callable[[], float] = default_timer, number: int = default_number,
              globals: Literal[None] = None) -> float:
    return _unknown_text()

def timeit(stmt: str, *, timer: Callable[[], float] = default_timer, number: int = default_number,
           globals: Literal[None] = None) -> float:
    return _unknown_text()

def timeit[S](stmt: Callable[[], S], setup: str, timer: Callable[[], float] = default_timer,
              number: int = default_number, globals: Literal[None] = None) -> float:
    return _unknown_text()

def _unknown_text() -> float:
    RefuseLater(False, "code in a text that is only known while the program runs is not supported yet")
    return 0.0

def repeat[S, T](stmt: Callable[[], S], setup: Callable[[], T], timer: Callable[[], float] = default_timer,
                 repeat: int = default_repeat, number: int = default_number,
                 globals: Literal[None] = None) -> list[float]:
    return [timeit(stmt, setup, timer, number) for _ in range(repeat)]

def repeat(stmt: str = "pass", setup: str = "pass", timer: Callable[[], float] = default_timer,
           repeat: int = default_repeat, number: int = default_number, globals: Literal[None] = None, *,
           code: Callable[[_TimeitRun], float]) -> list[float]:
    return [code(_TimeitRun(timer, number)) for _ in range(repeat)]

def repeat[S](stmt: Callable[[], S], *, timer: Callable[[], float] = default_timer, repeat: int = default_repeat,
              number: int = default_number, globals: Literal[None] = None) -> list[float]:
    return [_timeit_rounds(stmt, timer, number) for _ in range(repeat)]

def repeat[T](*, setup: Callable[[], T], timer: Callable[[], float] = default_timer, repeat: int = default_repeat,
              number: int = default_number, globals: Literal[None] = None) -> list[float]:
    return [timeit(_nothing, setup, timer, number) for _ in range(repeat)]

def repeat(*, timer: Callable[[], float] = default_timer, repeat: int = default_repeat, number: int = default_number,
           globals: Literal[None] = None) -> list[float]:
    return [_timeit_rounds(_nothing, timer, number) for _ in range(repeat)]

def repeat[T](stmt: str, setup: Callable[[], T], timer: Callable[[], float] = default_timer,
              repeat: int = default_repeat, number: int = default_number, globals: Literal[None] = None, *,
              code: Callable[[_TimeitRun], float]) -> list[float]:
    return [timeit(stmt, setup, timer, number, code=code) for _ in range(repeat)]

def repeat[S](stmt: Callable[[], S], setup: str, timer: Callable[[], float] = default_timer,
              repeat: int = default_repeat, number: int = default_number, globals: Literal[None] = None, *,
              code: Callable[[], None]) -> list[float]:
    return [timeit(stmt, setup, timer, number, code=code) for _ in range(repeat)]

def repeat[T](stmt: str, setup: T, timer: Callable[[], float] = default_timer, repeat: int = default_repeat,
              number: int = default_number, globals: Literal[None] = None) -> list[float]:
    return [_unknown_text()]

def repeat(stmt: str, *, timer: Callable[[], float] = default_timer, repeat: int = default_repeat,
           number: int = default_number, globals: Literal[None] = None) -> list[float]:
    return [_unknown_text()]

def repeat[S](stmt: Callable[[], S], setup: str, timer: Callable[[], float] = default_timer,
              repeat: int = default_repeat, number: int = default_number,
              globals: Literal[None] = None) -> list[float]:
    return [_unknown_text()]

class Timer:
    def __init__(self, _run: Callable[[int], float]) -> None:
        self._run = _run

    def timeit(self, number: int = default_number) -> float:
        return self._run(number)

    def repeat(self, repeat: int = default_repeat, number: int = default_number) -> list[float]:
        return [self._run(number) for _ in range(repeat)]

    def autorange(self, callback: Callable[[int, float], object] | None = None,
                  target_time: float = default_target_time) -> tuple[int, float]:
        size = 1
        while True:
            for number in (size, 2 * size, 5 * size):
                taken = self._run(number)
                if callback is not None:
                    callback(number, taken)
                if taken >= target_time:
                    return number, taken
            size *= 10

def Timer[S, T](stmt: Callable[[], S], setup: Callable[[], T], timer: Callable[[], float] = default_timer,
                globals: Literal[None] = None) -> Timer:
    return Timer(lambda number: timeit(stmt, setup, timer, number))

def Timer(stmt: str = "pass", setup: str = "pass", timer: Callable[[], float] = default_timer,
          globals: Literal[None] = None, *, code: Callable[[_TimeitRun], float]) -> Timer:
    return Timer(lambda number: code(_TimeitRun(timer, number)))

def Timer[S](stmt: Callable[[], S], *, timer: Callable[[], float] = default_timer,
             globals: Literal[None] = None) -> Timer:
    return Timer(lambda number: _timeit_rounds(stmt, timer, number))

def Timer[T](*, setup: Callable[[], T], timer: Callable[[], float] = default_timer,
             globals: Literal[None] = None) -> Timer:
    return Timer(lambda number: timeit(_nothing, setup, timer, number))

def Timer(*, timer: Callable[[], float] = default_timer, globals: Literal[None] = None) -> Timer:
    return Timer(lambda number: _timeit_rounds(_nothing, timer, number))

def Timer[T](stmt: str, setup: Callable[[], T], timer: Callable[[], float] = default_timer,
             globals: Literal[None] = None, *, code: Callable[[_TimeitRun], float]) -> Timer:
    return Timer(lambda number: timeit(stmt, setup, timer, number, code=code))

def Timer[S](stmt: Callable[[], S], setup: str, timer: Callable[[], float] = default_timer,
             globals: Literal[None] = None, *, code: Callable[[], None]) -> Timer:
    return Timer(lambda number: timeit(stmt, setup, timer, number, code=code))

def Timer[T](stmt: str, setup: T, timer: Callable[[], float] = default_timer,
             globals: Literal[None] = None) -> Timer:
    return Timer(lambda number: _unknown_text())

def Timer(stmt: str, *, timer: Callable[[], float] = default_timer, globals: Literal[None] = None) -> Timer:
    return Timer(lambda number: _unknown_text())

def Timer[S](stmt: Callable[[], S], setup: str, timer: Callable[[], float] = default_timer,
             globals: Literal[None] = None) -> Timer:
    return Timer(lambda number: _unknown_text())
