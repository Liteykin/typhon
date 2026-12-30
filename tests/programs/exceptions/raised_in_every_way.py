"""Exceptions raised by class, by object and by a variable of several types, through every kind of block."""

import contextlib
from collections.abc import Iterator


def known(kind: int) -> ValueError | KeyError | OSError:
    if kind == 0:
        return ValueError("zero")
    if kind == 1:
        return KeyError("one")
    return FileNotFoundError(2, "gone", "a.txt")


def loud(kind: int) -> str:
    try:
        raise known(kind) from RuntimeError("why")
    except ValueError as error:
        return f"value {error} {error.__cause__!r}"
    except LookupError as error:
        return f"lookup {error} {error.__context__ is None}"
    except OSError as error:
        return f"file {error} {error.errno} {error.filename}"


@contextlib.contextmanager
def block(name: str) -> Iterator[str]:
    print("open", name)
    try:
        yield name.upper()
    except ValueError as error:
        print("caught", error)
    finally:
        print("close", name)


def through(kind: int) -> str:
    for turn in range(3):
        with block(f"b{turn}") as name:
            try:
                if turn == kind:
                    raise ValueError(name)
                if kind == 5:
                    return name
                if kind == 6:
                    continue
                if kind == 7:
                    break
            finally:
                print("finally", turn)
    else:
        return "all"
    return "left"


print([loud(kind) for kind in range(3)])
print([through(kind) for kind in (0, 5, 6, 7, 9)])


def nested(kind: int) -> None:
    try:
        try:
            if kind == 0:
                raise ValueError
            raise TypeError("t") from None
        except ValueError:
            raise KeyError("k")
        finally:
            print("inner", kind)
    except (KeyError, TypeError) as error:
        print(type(error).__name__, error, repr(error.__context__), error.__cause__, error.__suppress_context__)


nested(0)
nested(1)
