"""Managers that keep the class and the traceback of an exception, or pass them on."""

import sys
import traceback
from types import TracebackType


class Log:
    def __init__(self) -> None:
        self.seen: list[str] = []
        self.last: TracebackType | None = None

    def note(self, kind: type[BaseException] | None, trace: TracebackType | None) -> None:
        line = None if trace is None else trace.tb_lineno
        self.seen.append(f"{kind} {line}")

    def __enter__(self) -> Log:
        return self

    def __exit__(
        self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None
    ) -> bool:
        self.note(kind, trace)
        self.last = trace
        if trace is not None and error is not None:
            print(trace is error.__traceback__, trace.tb_lineno, kind is ValueError, kind == ZeroDivisionError)
            while trace.tb_next is not None:
                trace = trace.tb_next
                print("next", trace.tb_lineno, trace.tb_frame.f_code.co_name)
        return kind is not None


def fail(size: int) -> int:
    return 10 // (size - len(sys.argv))


log = Log()
with log:
    print("fine")
with log:
    print(fail(1))
with log:
    raise ValueError("own")
print(log.seen, log.last is None)
