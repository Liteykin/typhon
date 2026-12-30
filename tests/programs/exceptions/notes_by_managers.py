"""Notes from an `__exit__`, and contexts that go in a circle."""

import sys
import traceback


class Manager:
    def __enter__(self) -> "Manager":
        return self

    def __exit__(self, kind: object, error: BaseException | None, trace: object) -> None:
        if error is not None:
            error.add_note("left by a manager")
            print(error.__traceback__ is None, trace is None)


def work(text: str) -> int:
    with Manager():
        return int(text)


try:
    work(sys.argv[0])
except ValueError as error:
    print(error.__notes__)
    lines = traceback.format_exception(error)
    print(len(lines), lines[-1], end="")
    first, second = ValueError("first"), ValueError("second")
    first.__context__ = second
    second.__context__ = first
    try:
        raise first
    except ValueError:
        try:
            raise KeyError("third")
        except KeyError as third:
            print(repr(third.__context__), third.__context__ is first)
            print(traceback.format_exc().count("ValueError"))
