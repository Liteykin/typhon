"""An exception with the traceback of another one."""

import sys
from types import TracebackType


def inner(n: int) -> int:
    return 10 // n


def middle(n: int) -> int:
    return inner(n) + 1


def names(trace: TracebackType | None) -> list[str]:
    found: list[str] = []
    while trace is not None:
        code = trace.tb_frame.f_code
        found.append(f"{code.co_name}:{trace.tb_lineno}")
        trace = trace.tb_next
    return found


new = ValueError("new")
print(new.__traceback__ is None)
try:
    middle(len(sys.argv) - 1)
except ZeroDivisionError as error:
    trace = error.__traceback__
    print(names(trace))
    print(trace is error.__traceback__, trace == error.__traceback__)
    if trace is not None:
        print(trace.tb_next is trace.tb_next, type(trace).__name__, trace.tb_frame.f_code.co_filename == __file__)
        other = RuntimeError("other").with_traceback(trace.tb_next)
        print(names(other.__traceback__), other)
        other.__traceback__ = None
        print(names(other.__traceback__))
        raise other.with_traceback(trace.tb_next) from None
