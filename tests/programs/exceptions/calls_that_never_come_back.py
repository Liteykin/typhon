"""A function that always raises can stand anywhere, and nothing after it runs."""

import contextlib
from collections.abc import Callable, Iterator
from typing import Never


def stop(why: str = "stop") -> Never:
    raise ValueError(why)


def just_stop() -> None:
    stop("just")


def in_a_try() -> None:
    try:
        stop()
    except ValueError as error:
        print("caught", error)
        stop("again")
    finally:
        print("the end")


def in_every_part() -> None:
    try:
        raise KeyError("first")
    except KeyError:
        stop()
    except ValueError:
        stop()
    else:
        stop()
    finally:
        stop("finally")


def numbers() -> Iterator[int]:
    try:
        yield 1
        stop()
    finally:
        print("no more numbers")


@contextlib.contextmanager
def stops_after() -> Iterator[int]:
    try:
        yield 1
    finally:
        stop("after")


@contextlib.contextmanager
def catches() -> Iterator[int]:
    try:
        yield 1
    except ValueError as error:
        print("kept inside:", error)


@contextlib.contextmanager
def only_passes_on() -> Iterator[int]:
    yield 1
    print("never printed")


@contextlib.contextmanager
def may_stop_before() -> Iterator[int]:
    print("before")
    if len("a") == 1:
        stop("too early")
    yield 1


class StopsAtFirst:
    def __enter__(self) -> int:
        stop("enter")

    def __exit__(self, kind: object, error: object, trace: object) -> None:
        print("never printed")


class StopsAtLast:
    def __enter__(self) -> int:
        return 1

    def __exit__(self, kind: object, error: object, trace: object) -> None:
        stop("exit")


class NeverMade:
    def __init__(self) -> None:
        stop("init")


def after_a_block() -> None:
    with stops_after() as number:
        print(number)


def in_a_block() -> None:
    with stops_after():
        stop()


def in_two_blocks() -> None:
    with catches(), only_passes_on():
        stop()


def in_a_plain_block() -> None:
    with only_passes_on():
        stop()


def before_a_block() -> None:
    with may_stop_before():
        stop()


def entering() -> None:
    with StopsAtFirst() as number:
        print(number)


def leaving() -> None:
    with StopsAtLast():
        stop()


def making() -> None:
    made = NeverMade()
    print("never printed")


def in_a_loop() -> None:
    for number in numbers():
        stop("body")
    else:
        stop("else")


def after_a_loop() -> None:
    for number in numbers():
        print(number)
    else:
        stop("else")


def forever() -> None:
    while True:
        try:
            stop()
        finally:
            print("once")


def in_a_group() -> None:
    try:
        try:
            stop()
        finally:
            stop("inner")
    except* ValueError:
        stop("group")


def in_one_of_two_groups() -> None:
    try:
        raise ExceptionGroup("both", [ValueError("a"), KeyError("b")])
    except* ValueError:
        stop("group")
    except* KeyError:
        print("the other one")


def on_the_way_out() -> None:
    try:
        return
    finally:
        stop("return")


def raised_again() -> None:
    try:
        stop()
    except ValueError:
        raise


def raised_from() -> None:
    try:
        stop()
    except ValueError as error:
        raise KeyError("another") from error


def suppressed() -> None:
    with contextlib.suppress(ValueError):
        stop()
    with contextlib.suppress(KeyError):
        stop("not suppressed")


def size(value: int | str | None) -> int:
    match value:
        case int():
            return 1
        case str():
            stop("a text")
        case _:
            stop("something else")


def around(run: Callable[[], None]) -> None:
    @contextlib.contextmanager
    def inside() -> Iterator[None]:
        run()
        yield

    with inside():
        run()
    print([number for number in numbers()])


tried = [in_a_try, in_every_part, after_a_block, in_a_block, in_two_blocks, in_a_plain_block, before_a_block]
tried += [entering, leaving, making, in_a_loop, after_a_loop, forever, in_a_group, in_one_of_two_groups]
tried += [on_the_way_out, raised_again, raised_from, suppressed]
for each in tried:
    try:
        each()
        print(each.__name__, "came back")
    except (ValueError, KeyError, ExceptionGroup) as error:
        print(each.__name__, repr(error), repr(error.__context__), repr(error.__cause__))
for value in (1, "a", None):
    try:
        print(size(value))
    except ValueError as error:
        print(error)
for run in (lambda: None, just_stop):
    try:
        around(run)
    except ValueError as error:
        print(error)
